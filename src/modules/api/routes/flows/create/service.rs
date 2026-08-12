use axum::http::HeaderMap;

use super::{
    empty_to_none, normalized_system_id, now_iso, require_system_action, save_flow, truncate,
    ApiError, AppState, CreateFlowRequest, Flow, Uuid, Value,
};
use crate::modules::api::service::flows_route_service::access_policy;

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

    let mut db = state.lock_db()?;
    save_flow(&mut db, &flow)?;
    Ok(flow)
}

fn flow_for_create_request(
    request: CreateFlowRequest,
    system_id: String,
    id: String,
    created_at: String,
) -> Result<Flow, ApiError> {
    if request.goal.trim().is_empty() {
        return Err(ApiError::BadRequest("goal is required".to_string()));
    }
    if !request
        .report_template
        .as_ref()
        .is_none_or(Value::is_object)
    {
        return Err(ApiError::BadRequest(
            "report_template must be a JSON object".to_string(),
        ));
    }

    Ok(Flow {
        id,
        system_id: Some(system_id),
        name: request
            .name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| truncate(&request.goal, 40)),
        site_url: request.site_url,
        environments: request.environments,
        goal: request.goal,
        auth_hint: empty_to_none(request.auth_hint),
        success_hint: empty_to_none(request.success_hint),
        report_template: request.report_template,
        agent_count: request.agent_count,
        agent_roles: request.agent_roles,
        created_at,
    })
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
