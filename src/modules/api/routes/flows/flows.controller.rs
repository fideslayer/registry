use axum::http::HeaderMap;

use super::{
    can_view_system, empty_to_none, load_flows, normalized_system_id, now_iso,
    require_system_action, save_flow, truncate, ApiError, AppState, Arc, CreateFlowRequest, Flow,
    Json, State, Uuid, Value,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// List flows operation for the product API server.
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Flow>>, ApiError> {
    let flows = {
        let mut db = state.lock_db()?;
        load_flows(&mut db)?
    };
    let mut visible = Vec::new();
    for flow in flows {
        let Some(system_id) = flow.system_id.as_deref() else {
            continue;
        };
        if can_view_system(&state, &headers, system_id).await? {
            visible.push(flow);
        }
    }
    Ok(Json(visible))
}

/// Create flow operation for the product API server.
pub(crate) async fn create_flow(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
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

    let system_id = normalized_system_id(request.system_id.as_deref().unwrap_or_default())?;
    require_system_action(&state, &headers, &system_id, SystemAction::EditFlow).await?;

    let flow = Flow {
        id: Uuid::new_v4().to_string(),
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
        created_at: now_iso(),
    };

    let mut db = state.lock_db()?;
    save_flow(&mut db, &flow)?;
    Ok(Json(flow))
}
