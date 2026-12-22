use std::collections::BTreeMap;

use axum::http::{header, HeaderMap, StatusCode};
use serde::Deserialize;

use super::{user_management_settings::UserManagementSettings, ApiError};

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
/// Authenticated principal trusted from the Auth Service verification response.
pub struct AuthenticatedPrincipal {
    /// Internal user identifier used by product authorization.
    pub user_id: String,
    /// External Auth0 subject claim.
    pub auth0_sub: String,
    /// Email claim from the verified token when present.
    pub email: Option<String>,
    /// Email verification claim from the verified token.
    pub email_verified: bool,
    /// Workspace identifiers derived from trusted token claims.
    pub workspace_ids: Vec<String>,
    /// Workspace roles from the token claim, keyed by workspace id (`owner` or `member`).
    #[serde(default)]
    pub workspace_roles: BTreeMap<String, String>,
    /// OAuth client id from the token `azp` claim, absent on older Auth Service versions.
    #[serde(default)]
    pub client_id: Option<String>,
    /// Credential kind from Auth Service: `session` or `api_token`, absent on older versions.
    #[serde(default)]
    pub credential_type: Option<String>,
}

/// Extracts a bearer token from request headers.
pub(crate) fn bearer_token(headers: &HeaderMap) -> Result<&str, ApiError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|header_value| header_value.to_str().ok())
        .map(str::trim)
        .filter(|header_value| *header_value != "Bearer")
        .ok_or(ApiError::CredentialMissing)?;
    value
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or(ApiError::CredentialScheme)
}

/// Delegates bearer-token validation to Auth Service and returns its trusted principal.
pub(crate) async fn authenticated_principal(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<AuthenticatedPrincipal, ApiError> {
    settings.validate_for_startup()?;
    if let Some(principal) =
        super::scoped_registry_token::scoped_principal(headers, client, settings).await?
    {
        return Ok(principal);
    }
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = client
        .post(format!("{}/v1/verify", settings.auth_service_url))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("X-Auth-Service-Key", &settings.auth_service_api_key)
        .headers(trace_headers)
        // Cloud Run's front end rejects a bodiless POST without Content-Length (411).
        .header(header::CONTENT_LENGTH, "0")
        .send()
        .await?;
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(super::refused_credential(client, &settings.auth_service_url, &settings.auth_service_api_key).await);
    }
    response
        .error_for_status()?
        .json()
        .await
        .map_err(ApiError::from)
}

#[cfg(test)]
pub(crate) use authenticated_principal as authenticated_principal_for_test;
#[cfg(test)]
pub(crate) use bearer_token as bearer_token_for_test;

#[cfg(test)]
#[path = "../user_management_tests/verify_response.rs"]
mod verify_response_tests;
