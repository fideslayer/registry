/// Performs the `authorize_system_action` internal operation.
async fn authorize_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let workspace_id = load_system(state, system_id)?.map(|system| system.workspace_id);
    let Some(workspace_id) = workspace_id else {
        return Ok(false);
    };
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!(
            "{}/v1/authorize",
            state.settings.user_management.auth_service_url
        ))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers)
        .json(&serde_json::json!({
            "action": action_name(action),
            "resource": {
                "resource_type": "system",
                "resource_id": system_id,
                "workspace_id": workspace_id,
            },
            "context": {"mfa_required": false},
        }))
        .send()
        .await?;
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    Ok(response
        .error_for_status()?
        .json::<AuthorizationDecision>()
        .await?
        .allow)
}

#[derive(Deserialize)]
/// Defines the `AuthorizationDecision` internal type.
struct AuthorizationDecision {
    /// Holds the `allow` value.
    allow: bool,
}

/// Performs the `action_name` internal operation.
const fn action_name(action: SystemAction) -> &'static str {
    match action {
        SystemAction::ViewSystem | SystemAction::ViewReport => "view",
        SystemAction::EditSystem
        | SystemAction::ManageEnvironments
        | SystemAction::CreateFlow
        | SystemAction::EditFlow
        | SystemAction::ManageReports
        | SystemAction::TriggerRun => "edit",
        SystemAction::ManageAccess => "manage_access",
        SystemAction::DeleteSystem => "delete",
    }
}

/// Performs the `required_flow_system_id` internal operation.
pub(crate) fn required_flow_system_id(flow: &Flow) -> Result<&str, ApiError> {
    flow.system_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::BadRequest("flow.system_id is required".to_string()))
}

/// Performs the `normalized_system_id` internal operation.
pub(crate) fn normalized_system_id(value: &str) -> Result<String, ApiError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ApiError::BadRequest("system_id is required".to_string()));
    }
    uuid::Uuid::parse_str(trimmed)
        .map(|system_id| system_id.to_string())
        .map_err(|_error| ApiError::BadRequest("system_id must be a UUID".to_string()))
}

/// Performs the `run_belongs_to_viewable_system` internal operation.
pub(crate) fn run_belongs_to_viewable_system(run: &Run, flows: &[Flow]) -> Option<String> {
    flows
        .iter()
        .find(|flow| flow.id == run.flow_id)
        .and_then(|flow| flow.system_id.clone())
}
