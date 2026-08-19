use axum::http::HeaderMap;

use super::{
    load_flow, require_system_action, save_flow, ApiError, AppState, Flow, UpdateFlowRequest,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, flowchart::validate_mermaid_flowchart,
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
    state.with_db(|db| save_flow(db, &flow))?;
    Ok(flow)
}

fn load_persisted_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))
}

pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    if request.name.trim().is_empty() || request.skill.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "name and skill are required".to_string(),
        ));
    }
    flow.name = request.name.trim().to_string();
    flow.skill = request.skill.trim().to_string();
    if let Some(mermaid_flowchart) = request.mermaid_flowchart.as_deref() {
        flow.mermaid_flowchart = validate_mermaid_flowchart(mermaid_flowchart)?;
    }
    Ok(flow)
}

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;
