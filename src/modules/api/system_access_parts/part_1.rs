use axum::http::{header, HeaderMap, StatusCode};

use serde::Deserialize;

use super::{
    bearer_token, load_runs, systems_repository::load_system, verify_gateway_context, ApiError,
    AppState, Flow, Run, StoredRun,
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
    let secret = state.settings.mcp_gateway_context_secret.as_deref()?;
    let principal = verify_gateway_context(headers, secret, chrono::Utc::now().timestamp()).ok()?;
    let workspace_id = load_system(state, system_id).ok()??.workspace_id;
    Some(workspace_id == principal.workspace_id)
}

/// Requires an Auth Service workspace-membership decision for a supplied workspace.
///
/// Auth Service owns workspace metadata and resolves membership through its
/// workspace-scoped authorization policy.
/// Registry consumes its protected workspace-read result rather than trusting Auth0
/// claims or caller-provided workspace membership.
pub(crate) async fn require_workspace_membership(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<(), ApiError> {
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
