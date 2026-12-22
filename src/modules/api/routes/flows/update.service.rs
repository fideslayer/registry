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
#[path = "update_transform/transform.rs"]
mod transform;
/// Move of a Flow to another System.
#[path = "update.move.rs"]
mod move_system;

use load::load_persisted_flow;
use move_system::{authorize_move, save_update};
pub(crate) use transform::flow_for_update_request;

/// Validates, authorizes, and persists an update to one Flow.
pub(crate) async fn update_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    request: UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    let persisted = load_persisted_flow(state, flow_id)?;
    let source = persisted.system_id.clone().ok_or(ApiError::NotFound)?;
    let mut flow = flow_for_update_request(persisted, &request)?;
    require_system_action(
        state,
        headers,
        &source,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    authorize_move(state, headers, &mut flow, request.system_id.as_deref()).await?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    let reports = state.with_db(load_reports)?;
    validate_report_ids(&flow.report_ids, system_id, &reports)?;
    crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions(&flow.instructions).await?;
    state.with_db(|db| save_update(db, &source, &flow))?;
    Ok(flow)
}

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;
