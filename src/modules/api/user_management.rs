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
        .ok_or(ApiError::Unauthorized)?;
    value
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or(ApiError::Unauthorized)
}

/// Delegates bearer-token validation to Auth Service and returns its trusted principal.
pub(crate) async fn authenticated_principal(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<AuthenticatedPrincipal, ApiError> {
    settings.validate_for_startup()?;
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
        return Err(ApiError::Unauthorized);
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
mod verify_response_tests {
    use super::AuthenticatedPrincipal;

    #[test]
    fn verify_response_without_fact_fields_still_parses() {
        let json = r#"{"user_id":"u1","auth0_sub":"auth0|u1","email":null,
            "email_verified":true,"workspace_ids":[]}"#;
        let principal: AuthenticatedPrincipal = serde_json::from_str(json).expect("older shape");
        assert_eq!(principal.client_id, None);
        assert_eq!(principal.credential_type, None);
    }

    #[test]
    fn verify_response_with_fact_fields_is_read() {
        let json = r#"{"user_id":"u1","auth0_sub":"auth0|u1","email":null,
            "email_verified":true,"workspace_ids":[],
            "client_id":"web-client","credential_type":"session"}"#;
        let principal: AuthenticatedPrincipal = serde_json::from_str(json).expect("new shape");
        assert_eq!(principal.client_id.as_deref(), Some("web-client"));
        assert_eq!(principal.credential_type.as_deref(), Some("session"));
    }
}
