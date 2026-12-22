use axum::http::HeaderMap;

use super::storage_service::{delete_flow as delete_persisted_flow, flow_has_runs};
use super::{load_flow, load_run_suites, require_system_action, ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy;

/// Authorizes and deletes one Flow unless a Run or Run Suite still references it.
pub(crate) async fn delete_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<(), ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(
        state,
        headers,
        system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    state.with_db(|db| {
        if flow_has_runs(db, flow_id)? {
            return Err(still_referenced("runs"));
        }
        let suites = load_run_suites(db)?;
        if suites
            .iter()
            .any(|suite| suite.flow_ids.iter().any(|id| id == flow_id))
        {
            return Err(still_referenced("run suites"));
        }
        delete_persisted_flow(db, flow_id)?;
        Ok(())
    })
}

/// Builds the refusal for a Flow that other records still reference.
fn still_referenced(owner: &str) -> ApiError {
    ApiError::BadRequest(format!(
        "flow cannot be deleted while {owner} still reference it"
    ))
}
