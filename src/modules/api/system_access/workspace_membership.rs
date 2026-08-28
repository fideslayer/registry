use axum::http::{header, HeaderMap, StatusCode};

use super::super::{bearer_token, ApiError, AppState};

/// Requires Auth Service confirmation that the caller can access a workspace.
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
