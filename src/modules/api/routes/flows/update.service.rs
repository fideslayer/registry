use axum::http::HeaderMap;

use super::{
    load_flow, load_reports, require_system_action, save_flow, ApiError, AppState, Flow,
    UpdateFlowRequest,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, validate_report_ids,
};

/// Persistence lookup supporting Flow update operations.
#[path = "update.load.rs"]
mod load;
/// Request-field transformation supporting Flow update operations.
#[path = "update.transform.rs"]
mod transform;

use load::load_persisted_flow;
pub(crate) use transform::flow_for_update_request;

/// Validates, authorizes, and persists an update to one Flow.
pub(crate) async fn update_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    request: UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    let persisted = load_persisted_flow(state, flow_id)?;
    let instructions_changed = request.instructions.as_deref().is_some_and(|value| value != persisted.instructions);
    let flow = flow_for_update_request(persisted, &request)?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(
        state,
        headers,
        system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    if instructions_changed {
        crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions(&flow.instructions).await?;
    }
    let reports = state.with_db(load_reports)?;
    validate_report_ids(&flow.report_ids, system_id, &reports)?;
    state.with_db(|db| save_flow(db, &flow))?;
    Ok(flow)
}

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;
