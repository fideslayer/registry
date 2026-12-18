use axum::http::HeaderMap;

use super::{now_iso, ApiError, AppState, Run};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

/// Authorizes and archives a run.
pub(crate) async fn archive_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.archived_at.get_or_insert_with(now_iso);
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    Ok(stored.run)
}

/// Authorizes and restores an archived run.
pub(crate) async fn unarchive_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.archived_at = None;
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    Ok(stored.run)
}
