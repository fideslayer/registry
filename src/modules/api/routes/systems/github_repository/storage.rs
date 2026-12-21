use sea_query::{Alias, Expr, ExprTrait, OnConflict, Query};

use super::{load_links, parsed_id, SystemGithubRepository};
use crate::modules::api::{
    query::execute,
    service::{ApiError, AppState},
};

/// Table of the links between Systems and GitHub repositories.
const TABLE: &str = "system_github_repositories";
/// Columns written when a System link is inserted.
const COLUMNS: [&str; 4] = [
    "system_id",
    "github_repository_id",
    "repository",
    "created_at",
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

/// Inserts the System link or replaces its only link, in one transaction.
/// Refuses a System with more than one link and changes nothing.
/// A new save of the same repository keeps `created_at`, the first link time.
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
    let upsert = Query::insert()
        .into_table(Alias::new(TABLE))
        .columns(COLUMNS.map(Alias::new))
        .values_panic([
            id.into(),
            repository_id.into(),
            repository.into(),
            crate::modules::api::clock::now_rfc3339().into(),
        ])
        .on_conflict(
            OnConflict::columns(KEY.map(Alias::new))
                .update_column(Alias::new("repository"))
                .to_owned(),
        )
        .to_owned();
    state.with_db(|db| {
        let mut transaction = db.transaction()?;
        // A new link needs a key share lock on the System row, so none can appear before the commit.
        transaction.query("SELECT 1 FROM systems WHERE id = $1 FOR UPDATE", &[&id])?;
        let count = "SELECT 1 FROM system_github_repositories WHERE system_id = $1";
        if transaction.query(count, &[&id])?.len() > 1 {
            return Err(more_than_one_link());
        }
        execute(&mut transaction, others)?;
        execute(&mut transaction, upsert)?;
        transaction.commit()?;
        Ok(SystemGithubRepository {
            system_id: system_id.into(),
            repository_id: repository_id.into(),
            repository: repository.into(),
        })
    })
}

/// Deletes the only link of a System and reports whether one existed. Refuses more than one link.
pub(super) fn delete_only_link(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let Some(link) = load_link(state, system_id)? else {
        return Ok(false);
    };
    let delete = Query::delete()
        .from_table(Alias::new(TABLE))
        .and_where(Expr::col(Alias::new("system_id")).eq(parsed_id(system_id)?))
        .and_where(Expr::col(Alias::new("github_repository_id")).eq(link.repository_id))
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
