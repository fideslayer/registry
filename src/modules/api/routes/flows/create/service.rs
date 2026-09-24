use axum::http::HeaderMap;

use super::{
    load_reports, normalized_system_id, now_iso, require_system_action, save_flow, truncate,
    ApiError, AppState, CreateFlowRequest, Flow, Uuid,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, flowchart::validate_mermaid_flowchart, validate_report_ids,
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
        flow.system_id.as_deref().ok_or(ApiError::NotFound)?,
        &reports,
    )?;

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
    if request.instructions.trim().is_empty() {
        return Err(ApiError::BadRequest("instructions is required".to_string()));
    }

    Ok(Flow {
        id,
        system_id: Some(system_id),
        name: request
            .name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| truncate(&request.instructions, 40)),
        instructions: request.instructions,
        mermaid_flowchart: request
            .mermaid_flowchart
            .as_deref()
            .map(validate_mermaid_flowchart)
            .transpose()?
            .unwrap_or_default(),
        report_ids: request.report_ids,
        tags: request.tags,
        created_at,
    })
}


#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
