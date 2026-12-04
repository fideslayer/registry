use std::collections::HashSet;

use sea_query::{Alias, Expr, ExprTrait, Query};

use super::systems_repository_projection::{system_id_as_text, SYSTEMS};
use crate::modules::api::{
    query::{execute, query_map},
    service::{ApiError, AppState},
};

/// Returns the ids of the Systems that keep a PR approval after a new commit.
#[tracing::instrument(err, skip(state))]
pub(crate) fn system_ids_keeping_approvals(state: &AppState) -> Result<HashSet<String>, ApiError> {
    let select = Query::select()
        .expr(system_id_as_text())
        .from(Alias::new(SYSTEMS))
        .and_where(Expr::col(Alias::new("dismiss_stale_approvals")).eq(false))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned();
    Ok(state
        .with_db(|db| query_map(db, select, |row| row.try_get::<_, String>(0)))?
        .into_iter()
        .collect())
}

/// Sets whether a new commit dismisses the PR approval of one System.
#[tracing::instrument(err, skip(state))]
pub(crate) fn set_dismiss_stale_approvals(
    state: &AppState,
    system_id: &str,
    dismiss: bool,
) -> Result<(), ApiError> {
    let system_id = uuid::Uuid::parse_str(system_id)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))?;
    state.with_db(|db| {
        let updated = execute(
            db,
            Query::update()
                .table(Alias::new(SYSTEMS))
                .value(Alias::new("dismiss_stale_approvals"), dismiss)
                .and_where(Expr::col(Alias::new("id")).eq(system_id))
                .to_owned(),
        )?;
        if updated == 0 {
            return Err(ApiError::NotFound);
        }
        Ok(())
    })
}

/// Reports whether a new commit dismisses the PR approval of one System. True when no row matches.
pub(crate) fn dismisses_stale_approvals(
    state: &AppState,
    system_id: &str,
) -> Result<bool, ApiError> {
    let system_id = uuid::Uuid::parse_str(system_id)
        .map_err(|error| ApiError::BadRequest(format!("invalid system ID: {error}")))?;
    let select = Query::select()
        .column(Alias::new("dismiss_stale_approvals"))
        .from(Alias::new(SYSTEMS))
        .and_where(Expr::col(Alias::new("id")).eq(system_id))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned();
    let values = state.with_db(|db| query_map(db, select, |row| row.try_get::<_, bool>(0)))?;
    Ok(values.first().copied().unwrap_or(true))
}
