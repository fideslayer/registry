use axum::http::{header, HeaderMap, StatusCode};

use serde::Deserialize;

use super::{
    bearer_token, gateway_context_workspace_id, load_runs, systems_repository::load_system,
    ApiError, AppState, Flow, Run, StoredRun,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Performs the `require_system_action` internal operation.
pub(crate) async fn require_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    if authorize_system_action(state, headers, &system_id, action).await? {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

/// Performs the `can_view_system` internal operation.
pub(crate) async fn can_view_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    if let Some(allowed) = gateway_context_can_view_system(state, headers, &system_id) {
        return Ok(allowed);
    }
    authorize_system_action(state, headers, &system_id, SystemAction::ViewSystem).await
}

/// Checks whether a verified gateway context scopes the system to the selected workspace.
fn gateway_context_can_view_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Option<bool> {
    let selected = gateway_context_workspace_id(state, headers)?;
    let workspace_id = load_system(state, system_id).ok()??.workspace_id;
    Some(workspace_id == selected)
}

/// Requires an Auth Service workspace-membership decision for a supplied workspace.
///
/// Auth Service owns workspace metadata and resolves membership through `OpenFGA`.
/// Registry consumes its protected workspace-read result rather than trusting Auth0
/// claims or caller-provided workspace membership. A verified MCP gateway context
/// is accepted only for the workspace the gateway signed.
pub(crate) async fn require_workspace_membership(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<(), ApiError> {
    if let Some(selected) = gateway_context_workspace_id(state, headers) {
        return (selected == workspace_id)
            .then_some(())
            .ok_or(ApiError::Forbidden);
    }
    state.settings.user_management.validate_for_startup()?;
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let encoded_workspace_id =
        url::form_urlencoded::byte_serialize(workspace_id.as_bytes()).collect::<String>();
    let response = state
        .client
        .get(format!(
            "{}/v1/workspaces/{encoded_workspace_id}",
            state.settings.user_management.auth_service_url
        ))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers)
        .send()
        .await?;
    match response.status() {
        StatusCode::UNAUTHORIZED => Err(ApiError::Unauthorized),
        StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => Err(ApiError::Forbidden),
        _ => {
            response.error_for_status()?;
            Ok(())
        }
    }
}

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

/// Performs the `load_runs_with_flows` internal operation.
pub(crate) fn load_runs_with_flows(
    state: &AppState,
) -> Result<(Vec<StoredRun>, Vec<Flow>), ApiError> {
    state.with_db(|db| Ok((load_runs(db)?, super::load_flows(db)?)))
}
