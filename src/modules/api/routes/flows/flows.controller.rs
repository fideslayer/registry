use super::{
    empty_to_none, load_flows, now_iso, save_flow, truncate, ApiError, AppState, Arc,
    CreateFlowRequest, Flow, Json, State, Uuid, Value,
};

/// List flows operation for the product API server.
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Flow>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(load_flows(&db)?))
}

/// Create flow operation for the product API server.
pub(crate) async fn create_flow(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    if request.site_url.trim().is_empty() && request.environments.is_empty() {
        return Err(ApiError::BadRequest(
            "site_url or environments are required".to_string(),
        ));
    }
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

    let flow = Flow {
        id: Uuid::new_v4().to_string(),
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

    let db = state.lock_db()?;
    save_flow(&db, &flow)?;
    Ok(Json(flow))
}
