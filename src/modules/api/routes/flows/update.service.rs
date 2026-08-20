use axum::http::HeaderMap;

use super::{
    load_flow, load_reports, require_system_action, save_flow, ApiError, AppState, Flow,
    UpdateFlowRequest,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, flowchart::validate_mermaid_flowchart, validate_report_ids,
};

/// Validates, authorizes, and persists an update to one Flow.
pub(crate) async fn update_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    request: UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    let flow = flow_for_update_request(load_persisted_flow(state, flow_id)?, &request)?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(
        state,
        headers,
        system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    let reports = state.with_db(load_reports)?;
    validate_report_ids(&flow.report_ids, system_id, &reports)?;
    state.with_db(|db| save_flow(db, &flow))?;
    Ok(flow)
}

/// Performs the `load_persisted_flow` internal operation.
fn load_persisted_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))
}

/// Performs the `flow_for_update_request` internal operation.
pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    if let Some(name) = request.name.as_deref() {
        flow.name = name.to_string();
    }
    if let Some(skill) = request.skill.as_deref() {
        flow.skill = skill.to_string();
    }
    if let Some(mermaid_flowchart) = request.mermaid_flowchart.as_deref() {
        flow.mermaid_flowchart = validate_mermaid_flowchart(mermaid_flowchart)?;
    }
    if let Some(report_ids) = &request.report_ids {
        flow.report_ids.clone_from(report_ids);
    }
    Ok(flow)
}

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;
