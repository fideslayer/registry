use sea_query::{Alias, Expr, ExprTrait, Query};

use super::{link_from_row, SystemGithubRepository};
use crate::modules::api::{query::query_map, service::{ApiError, AppState}};

/// Table holding one GitHub repository link per System.
const TABLE: &str = "system_github_repositories";

/// Loads every active System linked to one GitHub repository id. The link is not unique per repository.
pub(crate) fn load_links_by_repository_id(
    state: &AppState,
    repository_id: &str,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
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
        .and_where(column("github_repository_id").eq(repository_id))
        .and_where(Expr::col((systems, Alias::new("deleted_at"))).is_null())
        .to_owned();
    state.with_db(|db| query_map(db, select, link_from_row))
}
