use axum::http::HeaderMap;

use super::{
    load_flow, load_run, require_system_action, required_flow_system_id, ApiError, AppState,
    StoredRun,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Loads a Run and authorizes the requested action against its owning Flow's System.
pub(super) async fn load_authorized_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
    action: SystemAction,
) -> Result<StoredRun, ApiError> {
    let stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound))?;
    require_system_action(state, headers, required_flow_system_id(&flow)?, action).await?;
    Ok(stored)
}