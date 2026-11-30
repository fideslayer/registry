use sea_query::{Alias, Expr, ExprTrait, Order, Query};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, AppState, StoredRun},
};

/// Loads non-deleted Runs that recorded one repository identity and commit, newest first.
pub(super) fn runs_for_commit(
    state: &AppState,
    repository_id: &str,
    head_sha: &str,
) -> Result<Vec<StoredRun>, ApiError> {
    let select = Query::select()
        .column(Alias::new("data"))
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("github_repository_id")).eq(repository_id))
        .and_where(Expr::col(Alias::new("github_head_sha")).eq(head_sha))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .order_by(Alias::new("created_at"), Order::Desc)
        .order_by(Alias::new("id"), Order::Desc)
        .to_owned();
    state
        .with_db(|db| query_map(db, select, |row| row.try_get::<_, String>(0)))?
        .into_iter()
        .map(|data| serde_json::from_str::<StoredRun>(&data).map_err(ApiError::from))
        .collect()
}
