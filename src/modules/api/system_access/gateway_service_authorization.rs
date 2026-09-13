use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use super::super::{verify_gateway_context, ApiError, AppState, GatewayPrincipal};

/// Verifies the signed gateway identity assertion, without ever trusting the API key alone.
///
/// Fails closed when the context secret is not configured or when the signature is
/// missing, malformed, tampered, or expired.
pub(super) fn verified_gateway_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<GatewayPrincipal, ApiError> {
    let expected = state.settings.mcp_api_key.as_deref()
        .filter(|key| !key.is_empty()).ok_or(ApiError::Unauthorized)?;
    let provided = headers.get("x-mcp-api-key").and_then(|value| value.to_str().ok())
        .ok_or(ApiError::Unauthorized)?;
    if !bool::from(provided.as_bytes().ct_eq(expected.as_bytes())) {
        return Err(ApiError::Unauthorized);
    }
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or(ApiError::Unauthorized)?;
    verify_gateway_context(headers, secret, chrono::Utc::now().timestamp())
        .map_err(|_error| ApiError::Unauthorized)
}

#[derive(Serialize)]
/// Body sent to Auth Service's service-authenticated workspace action check.
struct CheckWorkspaceActionRequest<'request> {
    /// Subject already cryptographically verified from the signed gateway context.
    subject_id: &'request str,
    /// Workspace the action targets.
    workspace_id: &'request str,
    /// Workspace-scoped action being authorized.
    action: &'request str,
}

#[derive(Deserialize)]
/// Response from Auth Service's service-authenticated workspace action check.
struct WorkspaceActionDecision {
    /// Whether the subject's membership grants the requested action.
    allow: bool,
}

/// Confirms a workspace action for a subject already cryptographically verified from the
/// signed gateway context, using Auth Service's persisted membership record. The gateway
/// never holds or forwards a bearer token, so this authenticates service-to-service with
/// the internal `X-Auth-Service-Key` and an explicit subject instead.
///
/// Auth Service remains the authorization authority: it independently re-checks the
/// workspace membership and role from its own store rather than trusting the caller.
pub(super) async fn gateway_authorized_workspace_action(
    state: &AppState,
    subject_id: &str,
    workspace_id: &str,
    action: &str,
) -> Result<bool, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!(
            "{}/v1/service/workspace-actions/check",
            state.settings.user_management.auth_service_url
        ))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers)
        .json(&CheckWorkspaceActionRequest {
            subject_id,
            workspace_id,
            action,
        })
        .send()
        .await?;
    if response.status() == axum::http::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    Ok(response
        .error_for_status()?
        .json::<WorkspaceActionDecision>()
        .await?
        .allow)
}
