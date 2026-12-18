use sea_query::{Alias, Expr, ExprTrait, OnConflict, Query};

use super::{link_from_row, parsed_id, SystemGithubRepository};
use crate::modules::api::{
    query::{execute, query_optional},
    service::{ApiError, AppState},
};

/// Table holding one GitHub repository link per System.
const TABLE: &str = "system_github_repositories";
/// Columns written when a System link is inserted.
const COLUMNS: [&str; 4] = [
    "system_id",
    "github_repository_id",
    "repository",
    "created_at",
];
/// Columns replaced when a System already has a link; `created_at` keeps the first link time.
const UPDATED: [&str; 2] = ["github_repository_id", "repository"];

/// Loads the GitHub repository linked to one active System; a deleted System has no readable link.
pub(crate) fn load_link(
    state: &AppState,
    system_id: &str,
) -> Result<Option<SystemGithubRepository>, ApiError> {
    let (link, systems) = (Alias::new(TABLE), Alias::new("systems"));
    let column = |name: &str| Expr::col((link.clone(), Alias::new(name)));
    let select = Query::select()
        .expr(column("system_id").cast_as(Alias::new("text")))
        .expr(column("github_repository_id"))
        .expr(column("repository"))
        .from(link.clone())
        .inner_join(
            systems.clone(),
            Expr::col((systems.clone(), Alias::new("id"))).equals((link.clone(), Alias::new("system_id"))),
        )
        .and_where(column("system_id").eq(parsed_id(system_id)?))
        .and_where(Expr::col((systems, Alias::new("deleted_at"))).is_null())
        .to_owned();
    state.with_db(|db| query_optional(db, select, link_from_row))
}

/// Inserts or replaces the System link.
pub(super) fn save_link(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    repository: &str,
) -> Result<SystemGithubRepository, ApiError> {
    let id = parsed_id(system_id)?;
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
            OnConflict::column(Alias::new("system_id"))
                .update_columns(UPDATED.map(Alias::new))
                .to_owned(),
        )
        .to_owned();
    state.with_db(|db| {
        execute(db, upsert)?;
        Ok(SystemGithubRepository {
            system_id: system_id.into(),
            repository_id: repository_id.into(),
            repository: repository.into(),
        })
    })
}

/// Deletes the System link and reports whether one existed.
pub(crate) fn delete_link(state: &AppState, system_id: &str) -> Result<bool, ApiError> {
    let delete = Query::delete()
        .from_table(Alias::new(TABLE))
        .and_where(Expr::col(Alias::new("system_id")).eq(parsed_id(system_id)?))
        .to_owned();
    state.with_db(|db| Ok(execute(db, delete)? > 0))
}
