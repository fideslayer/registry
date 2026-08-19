use axum::{
    http::{header, HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;

use crate::modules::api::service::ApiError;

/// Maximum JSON body accepted by the client-auth diagnostics endpoint.
pub(crate) const MAX_DIAGNOSTIC_BODY_BYTES: usize = 1024;

/// Records a deliberately narrow, credential-free Auth0 token-acquisition failure.
#[utoipa::path(
    post,
    path = "/api/v1/client-auth/diagnostics",
    request_body = ClientAuthDiagnostic,
    responses(
        (status = 204, description = "Diagnostic accepted"),
        (status = 400, description = "Invalid or credential-bearing diagnostic"),
        (status = 413, description = "Diagnostic body exceeds 1 KiB")
    )
)]
pub(crate) async fn ingest_client_auth_diagnostic(
    headers: HeaderMap,
    Json(diagnostic): Json<ClientAuthDiagnostic>,
) -> Result<StatusCode, ApiError> {
    reject_credentials(&headers)?;
    diagnostic.validate()?;

    tracing::warn!(
        event = "client_auth_diagnostic",
        auth_provider = "auth0",
        failure = diagnostic.failure.as_str(),
        http_status = diagnostic.http_status,
        auth0_domain = %diagnostic.auth0_domain,
        "client auth token acquisition failed"
    );

    Ok(StatusCode::NO_CONTENT)
}

/// Strict, non-extensible diagnostic fields that are safe to write to application logs.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClientAuthDiagnostic {
    /// Auth0 OAuth failure category, mapped by the browser rather than copied from an error message.
    pub(crate) failure: ClientAuthFailure,
    /// Auth0 tenant/custom domain hostname only; URLs, ports, and query strings are rejected.
    pub(crate) auth0_domain: String,
    /// HTTP response status when Auth0 returned a response; omitted for browser/network failures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) http_status: Option<u16>,
}

impl ClientAuthDiagnostic {
    /// Enforces the narrow event schema before it reaches structured logs.
    fn validate(&self) -> Result<(), ApiError> {
        if !valid_auth0_domain(&self.auth0_domain)
            || self
                .http_status
                .is_some_and(|status| !(100..=599).contains(&status))
        {
            return Err(ApiError::BadRequest(
                "invalid client-auth diagnostic".to_string(),
            ));
        }
        Ok(())
    }
}

/// Fixed OAuth/browser failure classifications allowed in a diagnostic event.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ClientAuthFailure {
    /// Auth0 rejected the client/application authorization.
    UnauthorizedClient,
    /// Auth0 denied the requested authorization.
    AccessDenied,
    /// Auth0 rejected an OAuth grant.
    InvalidGrant,
    /// Browser session requires user authentication.
    LoginRequired,
    /// Browser session requires consent.
    ConsentRequired,
    /// Browser session requires user interaction.
    InteractionRequired,
    /// Browser could not receive an Auth0 response.
    NetworkError,
    /// Browser timed out before receiving an Auth0 response.
    Timeout,
    /// Browser observed an unmapped failure without forwarding its text.
    Unknown,
}

impl ClientAuthFailure {
    /// Returns the stable structured log value for this failure category.
    const fn as_str(&self) -> &'static str {
        match self {
            Self::UnauthorizedClient => "unauthorized_client",
            Self::AccessDenied => "access_denied",
            Self::InvalidGrant => "invalid_grant",
            Self::LoginRequired => "login_required",
            Self::ConsentRequired => "consent_required",
            Self::InteractionRequired => "interaction_required",
            Self::NetworkError => "network_error",
            Self::Timeout => "timeout",
            Self::Unknown => "unknown",
        }
    }
}

/// Rejects credential-bearing headers so this pre-auth endpoint cannot receive a bearer token.
fn reject_credentials(headers: &HeaderMap) -> Result<(), ApiError> {
    if headers.contains_key(header::AUTHORIZATION) || headers.contains_key(header::COOKIE) {
        return Err(ApiError::BadRequest(
            "client-auth diagnostics must not include credentials".to_string(),
        ));
    }
    Ok(())
}

/// Validates an Auth0 host without accepting a URL, query string, port, or user-info segment.
fn valid_auth0_domain(domain: &str) -> bool {
    if domain.is_empty()
        || domain.len() > 253
        || domain.contains(['/', '?', '#', '@', ':'])
        || domain.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return false;
    }

    domain != "localhost" && domain.contains('.')
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
