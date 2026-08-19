use axum::http::HeaderMap;

use super::{
    normalized_system_id, now_iso, require_system_action, save_flow, truncate, ApiError, AppState,
    CreateFlowRequest, Flow, Uuid,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, flowchart::validate_mermaid_flowchart,
};

/// Validates, authorizes, and persists a newly created flow.
pub(crate) async fn create_flow(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateFlowRequest,
) -> Result<Flow, ApiError> {
    let system_id = normalized_system_id(request.system_id.as_deref().unwrap_or_default())?;
    require_system_action(
        state,
        headers,
        &system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    let flow = flow_for_create_request(request, system_id, Uuid::new_v4().to_string(), now_iso())?;

    state.with_db(|db| save_flow(db, &flow))?;
    Ok(flow)
}

/// Performs the `flow_for_create_request` internal operation.
fn flow_for_create_request(
    request: CreateFlowRequest,
    system_id: String,
    id: String,
    created_at: String,
) -> Result<Flow, ApiError> {
    if request.skill.trim().is_empty() {
        return Err(ApiError::BadRequest("skill is required".to_string()));
    }

    Ok(Flow {
        id,
        system_id: Some(system_id),
        name: request
            .name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| truncate(&request.skill, 40)),
        skill: request.skill,
        mermaid_flowchart: request
            .mermaid_flowchart
            .as_deref()
            .map(validate_mermaid_flowchart)
            .transpose()?
            .unwrap_or_default(),
        created_at,
    })
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
