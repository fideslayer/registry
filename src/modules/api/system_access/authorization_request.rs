use axum::http::{header, HeaderMap, StatusCode};

use serde::Deserialize;

use super::super::{bearer_token, ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Sends an Auth Service authorization request and returns its allow decision.
pub(super) async fn request_system_authorization(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    workspace_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!("{}/v1/authorize", state.settings.user_management.auth_service_url))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers)
        .json(&super::authorization_payload::system_action(
            system_id,
            workspace_id,
            action,
        ))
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
/// Defines an Auth Service authorization decision.
struct AuthorizationDecision {
    /// Holds the allowed result.
    allow: bool,
}
