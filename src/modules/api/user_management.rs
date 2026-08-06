use std::sync::Arc;

use axum::{
    extract::{Extension, State},
    http::{header, HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};

use super::{
    system_members::delete_system_members_for_user,
    user_management_settings::UserManagementSettings, ApiError, AppState,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Authenticated principal projected by the standalone auth service.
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

/// Asks the standalone auth service to validate the bearer token and project a principal.
pub(crate) async fn authenticated_principal(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<AuthenticatedPrincipal, ApiError> {
    settings.validate_for_startup()?;
    let token = bearer_token(headers)?;
    #[cfg(test)]
    if let Some(user_id) = token
        .strip_prefix("test-sub:")
        .filter(|value| !value.is_empty())
    {
        return Ok(AuthenticatedPrincipal {
            user_id: user_id.to_string(),
            auth0_sub: user_id.to_string(),
            email: Some(format!("{user_id}@example.com")),
            email_verified: true,
            workspace_ids: vec!["workspace-main".to_string()],
        });
    }
    let response = client
        .post(format!("{}/v1/verify", settings.auth_service_base_url))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("x-auth-service-key", &settings.auth_service_api_key)
        .send()
        .await?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    response
        .error_for_status()?
        .json::<AuthenticatedPrincipal>()
        .await
        .map_err(ApiError::from)
}

/// Deletes product memberships, then deletes the corresponding Auth0 account.
pub(crate) async fn delete_account(
    State(state): State<Arc<AppState>>,
    Extension(principal): Extension<AuthenticatedPrincipal>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = bearer_token(&headers)?;
    {
        let db = state.lock_db()?;
        delete_system_members_for_user(&db, &principal.user_id)?;
    }
    state
        .client
        .delete(format!(
            "{}/v1/account",
            state.settings.user_management.auth_service_base_url
        ))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "x-auth-service-key",
            &state.settings.user_management.auth_service_api_key,
        )
        .send()
        .await?
        .error_for_status()?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
pub(crate) use authenticated_principal as authenticated_principal_for_test;
#[cfg(test)]
pub(crate) use bearer_token as bearer_token_for_test;
