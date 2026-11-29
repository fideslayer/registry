use axum::http::{header, HeaderMap, StatusCode};
use serde::Deserialize;

use crate::modules::api::service::{bearer_token, ApiError, AppState};

#[derive(Debug, Deserialize)]
/// GitHub Actions identity that Auth Service verified. Other claims are ignored.
pub(super) struct GithubActionIdentity {
    /// GitHub full repository name in `owner/name` form.
    pub(super) repository: String,
    /// GitHub numeric repository identifier.
    pub(super) repository_id: String,
}

/// Asks Auth Service to verify the caller's GitHub Actions token.
pub(super) async fn verify(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<GithubActionIdentity, ApiError> {
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!(
            "{}/v1/github-actions/verify",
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
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    Ok(response.error_for_status()?.json().await?)
}
