//! Reads the links between active Systems and GitHub repositories.
use sea_query::{Alias, Expr, ExprTrait, Func, Order, Query, SelectStatement};

use super::{link_from_row, parsed_id, SystemGithubRepository};
use crate::modules::api::{
    query::{query_map, query_optional},
    service::{systems_service::load_system, ApiError, AppState},
};

/// Table of the links between Systems and GitHub repositories.
const TABLE: &str = "system_github_repositories";

/// Names a column of the link table.
fn column(name: &str) -> Expr {
    Expr::col((Alias::new(TABLE), Alias::new(name)))
}

/// Selects the links of active Systems; a deleted System has no readable link.
fn active_links() -> SelectStatement {
    let (link, systems) = (Alias::new(TABLE), Alias::new("systems"));
    Query::select()
        .expr(column("system_id").cast_as(Alias::new("text")))
        .expr(column("github_repository_id"))
        .expr(column("repository"))
        .expr(column("pr_gate_enforcement"))
        .expr(column("dismiss_stale_approvals"))
        .from(link.clone())
        .inner_join(
            systems.clone(),
            Expr::col((systems.clone(), Alias::new("id"))).equals((link, Alias::new("system_id"))),
        )
        .and_where(Expr::col((systems, Alias::new("deleted_at"))).is_null())
        .to_owned()
}

/// Loads every GitHub repository linked to one active System, sorted by repository name.
pub(crate) fn load_links(
    state: &AppState,
    system_id: &str,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
    let select = active_links()
        .and_where(column("system_id").eq(parsed_id(system_id)?))
        .order_by((Alias::new(TABLE), Alias::new("repository")), Order::Asc)
        .order_by(
            (Alias::new(TABLE), Alias::new("github_repository_id")),
            Order::Asc,
        )
        .to_owned();
    state.with_db(|db| query_map(db, select, link_from_row))
}

/// Selects the link between one active System and one GitHub repository id.
pub(super) fn link_for_repository_query(
    system_id: &str,
    repository_id: &str,
) -> Result<SelectStatement, ApiError> {
    Ok(active_links()
        .and_where(column("system_id").eq(parsed_id(system_id)?))
        .and_where(column("github_repository_id").eq(repository_id))
        .to_owned())
}

/// Loads the link between one active System and one GitHub repository id.
pub(crate) fn load_link_for_repository(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
) -> Result<Option<SystemGithubRepository>, ApiError> {
    let select = link_for_repository_query(system_id, repository_id)?;
    state.with_db(|db| query_optional(db, select, link_from_row))
}

/// Loads every link of one GitHub repository name inside the workspace of the caller's System.
/// This is the tenant gate of the repository lookup: a link of another workspace is not visible,
/// so no System of another tenant is read. Names compare without case, as GitHub names do.
/// Several Systems of the workspace may link the same repository, so the result can hold more than one link.
pub(crate) fn load_workspace_links_by_name(
    state: &AppState,
    system_id: &str,
    repository: &str,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
    let Some(system) = load_system(state, system_id)? else {
        return Ok(Vec::new());
    };
    let select = active_links()
        .and_where(
            Expr::col((Alias::new("systems"), Alias::new("workspace_id"))).eq(system.workspace_id),
        )
        .and_where(Func::lower(column("repository")).eq(repository.to_lowercase()))
        .to_owned();
    state.with_db(|db| query_map(db, select, link_from_row))
}

/// Loads every active System linked to one GitHub repository id. The link is not unique per repository.
pub(crate) fn load_links_by_repository_id(
    state: &AppState,
    repository_id: &str,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
    let select = active_links()
        .and_where(column("github_repository_id").eq(repository_id))
        .to_owned();
    state.with_db(|db| query_map(db, select, link_from_row))
}

/// Finds the link that a request means. With one link the repository id can be absent; with more
/// than one link the request must name it. `None` when that repository, or any, is not linked.
pub(crate) fn load_requested_link(
    state: &AppState,
    system_id: &str,
    repository_id: Option<&str>,
) -> Result<Option<SystemGithubRepository>, ApiError> {
    if let Some(repository_id) = repository_id {
        return load_link_for_repository(state, system_id, repository_id);
    }
    let mut links = load_links(state, system_id)?;
    if links.len() > 1 {
        return Err(ApiError::BadRequest(
            "the System links to more than one GitHub repository; repository_id is required".into(),
        ));
    }
    Ok(links.pop())
}
