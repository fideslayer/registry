use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, AppState, StoredRun, FLOWS},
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
        .map(|data| serde_json::from_str::<StoredRun>(&data).map_err(ApiError::StoredData))
        .collect()
}

/// Correlated EXISTS that keeps only Runs whose Flow belongs to the System.
/// Flows keep their System only in the `data` JSON, which has no index. The EXISTS matches each
/// Run to its Flow through the `flows.id` primary key.
pub(super) fn run_flow_of_system(system_id: &str) -> SelectStatement {
    let flow_id = (Alias::new("runs"), Alias::new("flow_id"));
    Query::select()
        .expr(Expr::cust("1"))
        .from(Alias::new(FLOWS))
        .and_where(Expr::col((Alias::new(FLOWS), Alias::new("id"))).equals(flow_id))
        .and_where(Expr::cust(format!("{FLOWS}.data::jsonb ->> 'system_id'")).eq(system_id))
        .to_owned()
}

/// Finds the newest other commit of one pull request, ordered by the first Run of each commit.
/// A commit re-run later keeps its first position, so a newer commit still counts as newest.
/// Only Runs of the System's Flows count, so another System's Run on the same PR never blocks it.
pub(super) fn latest_pr_head_sha(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    pr_number: u64,
    except_sha: &str,
) -> Result<Option<String>, ApiError> {
    // A number beyond i64 cannot match any stored Run.
    let Ok(pr_number) = i64::try_from(pr_number) else {
        return Ok(None);
    };
    let select = Query::select()
        .column(Alias::new("github_head_sha"))
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("github_repository_id")).eq(repository_id))
        .and_where(Expr::col(Alias::new("github_pr_number")).eq(pr_number))
        .and_where(Expr::exists(run_flow_of_system(system_id)))
        .and_where(Expr::col(Alias::new("github_head_sha")).ne(except_sha))
        .and_where(Expr::col(Alias::new("github_head_sha")).is_not_null())
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .group_by_col(Alias::new("github_head_sha"))
        .order_by_expr(Expr::col(Alias::new("created_at")).min(), Order::Desc)
        .order_by_expr(Expr::col(Alias::new("id")).min(), Order::Desc)
        .limit(1)
        .to_owned();
    let shas = state.with_db(|db| query_map(db, select, |row| row.try_get::<_, String>(0)))?;
    Ok(shas.into_iter().next())
}
