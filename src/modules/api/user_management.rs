use axum::http::{header, HeaderMap};
use jsonwebtoken::{
    decode, decode_header,
    jwk::{Jwk, JwkSet},
    DecodingKey, Validation,
};
use serde::Deserialize;

use super::{user_management_settings::UserManagementSettings, ApiError};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Authenticated principal derived from a verified JWT.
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

#[derive(Debug, Deserialize)]
/// Verified JWT claims used to build the internal principal.
struct JwtClaims {
    /// Subject claim.
    sub: String,
    /// Optional email claim.
    email: Option<String>,
    /// Optional email verification claim.
    #[serde(default)]
    email_verified: bool,
    /// Namespaced workspace claim.
    #[serde(default, rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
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

/// Validates the JWT from headers and derives an internal principal.
pub(crate) async fn authenticated_principal(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<AuthenticatedPrincipal, ApiError> {
    settings.validate_for_startup()?;
    let token = bearer_token(headers)?;
    let algorithm = settings.algorithm()?;
    let header = decode_header(token).map_err(|_jwt_error| ApiError::Unauthorized)?;
    if header.alg != algorithm {
        return Err(ApiError::Unauthorized);
    }
    let kid = header.kid.ok_or(ApiError::Unauthorized)?;
    let jwks = load_jwks(client, settings).await?;
    let jwk = jwk_by_key_id(&jwks, &kid).ok_or(ApiError::Unauthorized)?;
    let key = DecodingKey::from_jwk(jwk).map_err(|_jwt_error| ApiError::Unauthorized)?;
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    validation.validate_nbf = true;
    validation.set_audience(&[settings.audience.as_str()]);
    validation.set_issuer(&[settings.issuer.as_str()]);
    let data = decode::<JwtClaims>(token, &key, &validation)
        .map_err(|_jwt_error| ApiError::Unauthorized)?;
    Ok(AuthenticatedPrincipal {
        user_id: data.claims.sub.clone(),
        auth0_sub: data.claims.sub,
        email: data.claims.email,
        email_verified: data.claims.email_verified,
        workspace_ids: data.claims.workspace_ids,
    })
}

async fn load_jwks(
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<JwkSet, ApiError> {
    if let Some(jwks_json) = settings
        .jwks_json
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        return serde_json::from_str(jwks_json).map_err(ApiError::from);
    }
    if settings.jwks_url.trim().is_empty() {
        return Err(ApiError::Configuration(
            "AUTH0_JWKS_URL is required".to_string(),
        ));
    }
    client
        .get(&settings.jwks_url)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await
        .map_err(ApiError::from)
}

fn jwk_by_key_id<'jwks>(jwks: &'jwks JwkSet, kid: &str) -> Option<&'jwks Jwk> {
    jwks.keys
        .iter()
        .find(|jwk| jwk.common.key_id.as_deref() == Some(kid))
}

#[cfg(test)]
pub(crate) use authenticated_principal as authenticated_principal_for_test;
#[cfg(test)]
pub(crate) use bearer_token as bearer_token_for_test;
