use axum::http::{header, HeaderMap};
use jsonwebtoken::{
    decode, decode_header,
    jwk::{Jwk, JwkSet},
    Algorithm, DecodingKey, Validation,
};
use serde::Deserialize;

use super::ApiError;

#[derive(Debug, Clone)]
/// User-management settings used to validate Auth0 JWTs.
pub struct UserManagementSettings {
    /// Expected issuer value for Auth0 JWTs.
    pub issuer: String,
    /// Expected API audience value for Auth0 JWTs.
    pub audience: String,
    /// Auth0 JWKS endpoint used outside tests.
    pub jwks_url: String,
    /// Optional inline JWKS JSON used by deterministic tests.
    pub jwks_json: Option<String>,
    /// Expected JWT signing algorithm, normally RS256 for Auth0.
    pub algorithm: String,
}

impl UserManagementSettings {
    /// Builds user-management settings from environment variables.
    pub(crate) fn from_env() -> Self {
        Self {
            issuer: env_or("AUTH0_ISSUER", ""),
            audience: env_or("AUTH0_AUDIENCE", ""),
            jwks_url: env_or("AUTH0_JWKS_URL", ""),
            jwks_json: env_first(&["AUTH0_JWKS_JSON"]),
            algorithm: env_or("AUTH0_JWT_ALGORITHM", "RS256"),
        }
    }

    fn algorithm(&self) -> Result<Algorithm, ApiError> {
        match self.algorithm.as_str() {
            "RS256" => Ok(Algorithm::RS256),
            "HS256" => Ok(Algorithm::HS256),
            _ => Err(ApiError::Configuration(format!(
                "unsupported AUTH0_JWT_ALGORITHM {}",
                self.algorithm
            ))),
        }
    }
}

impl Default for UserManagementSettings {
    fn default() -> Self {
        Self {
            issuer: String::new(),
            audience: String::new(),
            jwks_url: String::new(),
            jwks_json: None,
            algorithm: "RS256".to_string(),
        }
    }
}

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

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

#[cfg(test)]
pub(crate) use authenticated_principal as authenticated_principal_for_test;
#[cfg(test)]
pub(crate) use bearer_token as bearer_token_for_test;
