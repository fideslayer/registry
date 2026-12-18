use axum::http::{header, HeaderMap, StatusCode};

use super::super::{bearer_token, ApiError, AppState};
use super::gateway_service_authorization::{
    gateway_authorized_workspace_action, verified_gateway_principal,
};

/// Requires Auth Service confirmation that the caller can access a workspace.
///
/// Browser callers authenticate with a bearer token forwarded to Auth Service. The
/// `FidesLayer` Gateway deliberately never holds or forwards a bearer token for downstream
/// REST calls (see mcp-gateway#41): instead it signs the caller's subject and workspace
/// into `x-fideslayer-context-*` headers. When no bearer is present, this verifies that
/// signature and confirms the same membership through Auth Service using the
/// internal service credential, so both principal paths still require Auth Service's
/// authoritative membership check and neither can be satisfied by the API key alone.
pub(crate) async fn require_workspace_membership(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<(), ApiError> {
    state.settings.user_management.validate_for_startup()?;
    if let Some(subject) =
        super::super::verified_subject(headers, &state.client, workspace_id)
            .await?
    {
        return if gateway_authorized_workspace_action(state, &subject, workspace_id, "view").await?
        {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        };
    }
    if !headers.contains_key(axum::http::header::AUTHORIZATION) {
        let principal = verified_gateway_principal(state, headers)?;
        if principal.workspace_id != workspace_id {
            return Err(ApiError::Forbidden);
        }
        return if gateway_authorized_workspace_action(
            state,
            &principal.user_id,
            workspace_id,
            "view",
        )
        .await?
        {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        };
    }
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
