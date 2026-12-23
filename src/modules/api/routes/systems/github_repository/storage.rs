use sea_query::{Alias, Expr, ExprTrait, InsertStatement, OnConflict, Query};

use super::{link_from_row, load_links, parsed_id, SystemGithubRepository};
use crate::modules::api::{
    query::{execute, query_optional},
    service::{systems_route::ApprovalScope, ApiError, AppState},
};

/// Table of the links between Systems and GitHub repositories.
const TABLE: &str = "system_github_repositories";
/// Columns written when a System link is inserted.
const COLUMNS: [&str; 6] = [
    "system_id",
    "github_repository_id",
    "repository",
    "created_at",
    "pr_gate_enforcement",
    "dismiss_stale_approvals",
];
/// Columns that identify one link.
const KEY: [&str; 2] = ["system_id", "github_repository_id"];
/// Refuses a request that needs exactly one link of a System that has more.
fn more_than_one_link() -> ApiError {
    ApiError::Conflict(
        "the System links to more than one GitHub repository; this request needs exactly one link"
            .into(),
    )
}

/// Loads the GitHub repository linked to one active System; a deleted System has no readable link.
/// Refuses a System with more than one link, so no caller gets an arbitrary one.
pub(crate) fn load_link(
    state: &AppState,
    system_id: &str,
) -> Result<Option<SystemGithubRepository>, ApiError> {
    let mut links = load_links(state, system_id)?;
    if links.len() > 1 {
        return Err(more_than_one_link());
    }
    Ok(links.pop())
}

/// Builds the insert of one link and returns the row. For a link that exists it updates only the
/// `updated` columns, so `created_at` keeps the first link time.
fn upsert_link(id: uuid::Uuid, link: &SystemGithubRepository, updated: &[&str]) -> InsertStatement {
    let dismiss = link
        .approval_scope
        .map(ApprovalScope::dismisses_stale_approvals);
    Query::insert()
        .into_table(Alias::new(TABLE))
        .columns(COLUMNS.map(Alias::new))
        .values_panic([
            id.into(),
            link.repository_id.as_str().into(),
            link.repository.as_str().into(),
            crate::modules::api::clock::now_rfc3339().into(),
            link.pr_gate_enforcement.into(),
            dismiss.into(),
        ])
        .on_conflict(
            OnConflict::columns(KEY.map(Alias::new))
                .update_columns(updated.iter().map(|name| Alias::new(*name)))
                .to_owned(),
        )
        .returning(Query::returning().exprs([
            Expr::col(Alias::new("system_id")).cast_as(Alias::new("text")),
            Expr::col(Alias::new("github_repository_id")),
            Expr::col(Alias::new("repository")),
            Expr::col(Alias::new("pr_gate_enforcement")),
            Expr::col(Alias::new("dismiss_stale_approvals")),
        ]))
        .to_owned()
}

/// Adds one link of a System, or updates only the `updated` columns of that link. Other links stay.
/// One statement writes the name and the gate values, so no reader sees a link without its values.
pub(super) fn add_link(
    state: &AppState,
    link: &SystemGithubRepository,
    updated: &[&str],
) -> Result<SystemGithubRepository, ApiError> {
    let upsert = upsert_link(parsed_id(&link.system_id)?, link, updated);
    state
        .with_db(|db| query_optional(db, upsert, link_from_row))?
        .ok_or(ApiError::NotFound)
}

/// Inserts the System link or replaces its only link, in one transaction.
/// Refuses a System with more than one link and changes nothing.
pub(super) fn save_link(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    repository: &str,
) -> Result<SystemGithubRepository, ApiError> {
    let id = parsed_id(system_id)?;
    let others = Query::delete()
        .from_table(Alias::new(TABLE))
        .and_where(Expr::col(Alias::new("system_id")).eq(id))
        .and_where(Expr::col(Alias::new("github_repository_id")).ne(repository_id))
        .to_owned();
    let link = SystemGithubRepository {
        system_id: system_id.into(),
        repository_id: repository_id.into(),
        repository: repository.into(),
        pr_gate_enforcement: None,
        approval_scope: None,
    };
    // The gate values of a link that exists stay: this request does not name them.
    let upsert = upsert_link(id, &link, &["repository"]);
    state.with_db(|db| {
        let mut transaction = db.transaction()?;
        // A new link needs a key share lock on the System row, so none can appear before the commit.
        transaction.query("SELECT 1 FROM systems WHERE id = $1 FOR UPDATE", &[&id])?;
        let count = "SELECT 1 FROM system_github_repositories WHERE system_id = $1";
        if transaction.query(count, &[&id])?.len() > 1 {
            return Err(more_than_one_link());
        }
        execute(&mut transaction, others)?;
        let saved = query_optional(&mut transaction, upsert, link_from_row)?;
        transaction.commit()?;
        saved.ok_or(ApiError::NotFound)
    })
}

/// Deletes the only link of a System and reports whether one existed. Refuses more than one link.
/// The read and the delete run in one transaction under the System row lock that `save_link` takes,
/// so a concurrent PUT cannot change the link between them.
pub(super) fn delete_only_link(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let id = parsed_id(system_id)?;
    state.with_db(|db| {
        let mut transaction = db.transaction()?;
        transaction.query("SELECT 1 FROM systems WHERE id = $1 FOR UPDATE", &[&id])?;
        let linked = "SELECT l.github_repository_id FROM system_github_repositories l \
            JOIN systems s ON s.id = l.system_id \
            WHERE l.system_id = $1 AND s.deleted_at IS NULL";
        let rows = transaction.query(linked, &[&id])?;
        if rows.len() > 1 {
            return Err(more_than_one_link());
        }
        let Some(row) = rows.first() else {
            return Ok(false);
        };
        let repository_id: String = row.try_get(0)?;
        let delete = Query::delete()
            .from_table(Alias::new(TABLE))
            .and_where(Expr::col(Alias::new("system_id")).eq(id))
            .and_where(Expr::col(Alias::new("github_repository_id")).eq(repository_id))
            .to_owned();
        let deleted = execute(&mut transaction, delete)? > 0;
        transaction.commit()?;
        Ok(deleted)
    })
}

/// Deletes the link to one GitHub repository and reports whether it existed. Other links stay.
pub(super) fn delete_repository_link(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
) -> Result<bool, ApiError> {
    let delete = Query::delete()
        .from_table(Alias::new(TABLE))
        .and_where(Expr::col(Alias::new("system_id")).eq(parsed_id(system_id)?))
        .and_where(Expr::col(Alias::new("github_repository_id")).eq(repository_id))
        .to_owned();
    state.with_db(|db| Ok(execute(db, delete)? > 0))
}

/// Deletes every link of a System and reports whether one existed.
pub(crate) fn delete_link(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let delete = Query::delete()
        .from_table(Alias::new(TABLE))
        .and_where(Expr::col(Alias::new("system_id")).eq(parsed_id(system_id)?))
        .to_owned();
    state.with_db(|db| Ok(execute(db, delete)? > 0))
}
