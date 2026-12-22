use axum::http::HeaderMap;

use super::{
    load_reports, normalized_system_id, now_iso, require_system_action, save_flow, truncate,
    ApiError, AppState, CreateFlowRequest, Flow, Uuid,
};
use crate::modules::api::service::flows_route_service::{
    access_policy,
    content::{new_flow, FlowIdentity, RequiredFlowContent},
    validate_report_ids,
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
    crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions(&request.instructions).await?;
    let reports = state.with_db(load_reports)?;
    let flow = flow_for_create_request(request, system_id, Uuid::new_v4().to_string(), now_iso())?;
    validate_report_ids(
        &flow.report_ids,
        flow.system_id.as_deref().ok_or(ApiError::NO_SYSTEM)?,
        &reports,
    )?;

    state.with_db(|db| save_flow(db, &flow))?;
    Ok(flow)
}

/// Builds a new Flow from a create request, falling back to a goal-based name when blank.
pub(crate) fn flow_for_create_request(
    request: CreateFlowRequest,
    system_id: String,
    id: String,
    created_at: String,
) -> Result<Flow, ApiError> {
    let name = request
        .name
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| truncate(&request.instructions, 40));
    let mermaid_flowchart = request.mermaid_flowchart.as_deref().map(str::to_string);

    new_flow(
        FlowIdentity {
            id,
            system_id,
            report_ids: request.report_ids,
            created_at,
        },
        RequiredFlowContent {
            name,
            instructions: request.instructions,
            mermaid_flowchart,
            tags: request.tags,
        },
    )
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "service_update_tests.rs"]
mod update_tests;
