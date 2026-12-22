use axum::http::{header, HeaderMap};
use serde::Deserialize;

use crate::modules::api::service::{bearer_token, ApiError, AppState};

#[derive(Debug, Deserialize)]
/// GitHub Actions identity that Auth Service verified. Other claims are ignored.
pub(super) struct GithubActionIdentity {
    /// GitHub full repository name in `owner/name` form.
    pub(super) repository: String,
    /// GitHub numeric repository identifier.
    pub(super) repository_id: String,
    /// Git ref of the run, such as `refs/pull/7/merge` for a pull request event.
    #[serde(rename = "ref", default)]
    pub(super) git_ref: String,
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
        // Cloud Run's front end rejects a bodiless POST without Content-Length (411).
        .header(header::CONTENT_LENGTH, "0")
        .send()
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Auth Service token verification request failed");
            unavailable()
        })?;
    let status = response.status();
    // An Auth Service 4xx is not a 500. Only 401 and 403 refuse the token.
    if status == axum::http::StatusCode::UNAUTHORIZED {
        return Err(crate::modules::api::service::refused_credential(&state.client, &state.settings.user_management.auth_service_url, &state.settings.user_management.auth_service_api_key).await);
    }
    if status.is_client_error() {
        return Err(refusal(status));
    }
    if !status.is_success() {
        tracing::warn!(%status, "Auth Service token verification returned an error status");
        return Err(unavailable());
    }
    Ok(response.json().await?)
}

/// The error for a 4xx answer that is not 401.
fn refusal(status: axum::http::StatusCode) -> ApiError {
    if status == axum::http::StatusCode::FORBIDDEN {
        return ApiError::Unauthorized;
    }
    tracing::warn!(%status, "Auth Service did not check the token");
    ApiError::SignInUnavailable
}

/// Hides Auth Service failure details from the caller.
fn unavailable() -> ApiError {
    ApiError::Configuration("GitHub Actions token verification is unavailable".to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_rate_limit_is_not_a_refused_sign_in() {
        let error = super::refusal(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert!(matches!(error, super::ApiError::SignInUnavailable));
    }
}
