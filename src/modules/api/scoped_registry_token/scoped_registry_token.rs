use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use super::{bearer_token, ApiError};

/// Minimum wait between JWKS fetches, so unknown `kid` values cannot force a fetch per request.
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(30);

/// Longest a fetched JWKS is trusted, so a key that Auth Service removes stops working within one token lifetime.
const KEY_TTL: Duration = Duration::from_secs(600);

/// Public keys from the last JWKS fetch, keyed by `kid`.
struct KeyCache {
    /// When the JWKS was last fetched.
    fetched_at: Instant,
    /// Base64url Ed25519 public keys by `kid`.
    keys: BTreeMap<String, String>,
}

/// Process-wide JWKS cache, refreshed when a token names an unknown `kid`.
static KEY_CACHE: Mutex<Option<KeyCache>> = Mutex::new(None);

/// Environment settings for the scoped token. Any missing value disables the scoped path.
struct ScopedTokenConfig {
    /// Expected `iss`: the Auth Service origin.
    issuer: String,
    /// JWKS endpoint that lists the Auth Service public keys.
    jwks_url: String,
    /// Expected `aud`: this registry's own public URL.
    audience: String,
}

impl ScopedTokenConfig {
    /// Reads the scoped token settings, or `None` when any of them is unset.
    fn from_env() -> Option<Self> {
        let read = |key: &str| {
            std::env::var(key)
                .ok()
                .map(|value| value.trim().trim_end_matches('/').to_string())
                .filter(|value| !value.is_empty())
        };
        Some(Self {
            issuer: read("REGISTRY_TOKEN_ISSUER")?,
            jwks_url: read("REGISTRY_SCOPED_TOKEN_JWKS_URL")?,
            audience: read("API_BASE_URL")?,
        })
    }
}

/// Claims of a scoped registry token that the registry reads.
#[derive(Deserialize)]
struct ScopedClaims {
    /// User id of the token holder.
    sub: String,
    /// Workspace the token was issued for.
    workspace_id: String,
}

/// JWKS document from Auth Service.
#[derive(Deserialize)]
struct JwkSet {
    /// Public keys, possibly more than one during a rotation.
    keys: Vec<Jwk>,
}

/// One JWK entry from the JWKS document.
#[derive(Deserialize)]
struct Jwk {
    /// Key id that a token header names.
    kid: String,
    /// Key type, `OKP` for Ed25519.
    kty: String,
    /// Curve name, `Ed25519`.
    crv: String,
    /// Base64url public key.
    x: String,
}

/// Returns the subject of a valid scoped registry token for `workspace_id`.
///
/// Returns `Ok(None)` when the bearer is not an `EdDSA` token, so the caller keeps the Auth Service path.
pub(crate) async fn verified_subject(
    headers: &HeaderMap,
    client: &reqwest::Client,
    workspace_id: &str,
) -> Result<Option<String>, ApiError> {
    let Ok(token) = bearer_token(headers) else {
        return Ok(None);
    };
    let Ok(token_header) = decode_header(token) else {
        tracing::debug!("bearer is not a JWT; using the Auth Service path");
        return Ok(None);
    };
    if token_header.alg != Algorithm::EdDSA {
        return Ok(None);
    }
    let config = ScopedTokenConfig::from_env().ok_or(ApiError::Unauthorized)?;
    let kid = token_header.kid.ok_or(ApiError::Unauthorized)?;
    let public_key = public_key_for_kid(client, &config.jwks_url, &kid).await?;
    let subject = verify_claims(token, &public_key, &config, workspace_id).inspect_err(|_error| {
        tracing::warn!(kid = %kid, "scoped registry token rejected");
    })?;
    Ok(Some(subject))
}

/// Returns the public key for `kid`, fetching the JWKS again when the key is unknown.
async fn public_key_for_kid(
    client: &reqwest::Client,
    jwks_url: &str,
    kid: &str,
) -> Result<String, ApiError> {
    let cache_fresh = lock_cache()
        .as_ref()
        .is_some_and(|cache| cache.fetched_at.elapsed() < KEY_TTL);
    if cache_fresh {
        if let Some(key) = key_for_kid(&cached_keys(), kid) {
            return Ok(key);
        }
    }
    let may_refresh = lock_cache()
        .as_ref()
        .is_none_or(|cache| cache.fetched_at.elapsed() >= MIN_REFRESH_INTERVAL);
    if !may_refresh {
        return Err(ApiError::Unauthorized);
    }
    match fetch_keys(client, jwks_url).await {
        Ok(keys) => {
            let found = key_for_kid(&keys, kid);
            record_fetch(Some(keys));
            found.ok_or_else(|| {
                tracing::warn!(kid = %kid, "scoped registry token names an unknown kid");
                ApiError::Unauthorized
            })
        }
        Err(error) => {
            record_fetch(None);
            Err(error)
        }
    }
}

/// Stamps the cache with the time of a fetch, keeping the old keys when the fetch failed.
fn record_fetch(keys: Option<BTreeMap<String, String>>) {
    let mut cache = lock_cache();
    let previous = cache.take().map(|entry| entry.keys).unwrap_or_default();
    *cache = Some(KeyCache {
        fetched_at: Instant::now(),
        keys: keys.unwrap_or(previous),
    });
}

/// Fetches the Ed25519 public keys from the JWKS endpoint.
#[tracing::instrument(err, skip(client))]
async fn fetch_keys(
    client: &reqwest::Client,
    jwks_url: &str,
) -> Result<BTreeMap<String, String>, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let set = client
        .get(jwks_url)
        .headers(trace_headers)
        .send()
        .await?
        .error_for_status()?
        .json::<JwkSet>()
        .await?;
    Ok(set
        .keys
        .into_iter()
        .filter(|jwk| jwk.kty == "OKP" && jwk.crv == "Ed25519")
        .map(|jwk| (jwk.kid, jwk.x))
        .collect())
}

/// Checks signature, issuer, audience, expiry and workspace, then returns the subject.
fn verify_claims(
    token: &str,
    public_key: &str,
    config: &ScopedTokenConfig,
    workspace_id: &str,
) -> Result<String, ApiError> {
    let key = DecodingKey::from_ed_components(public_key).map_err(|_error| ApiError::Unauthorized)?;
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.leeway = 0;
    validation.set_issuer(&[config.issuer.as_str()]);
    validation.set_audience(&[config.audience.as_str()]);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    let claims = decode::<ScopedClaims>(token, &key, &validation)
        .map_err(|_error| ApiError::Unauthorized)?
        .claims;
    if claims.workspace_id != workspace_id {
        return Err(ApiError::Unauthorized);
    }
    Ok(claims.sub)
}

/// Returns the public key for `kid` from a key map.
fn key_for_kid(keys: &BTreeMap<String, String>, kid: &str) -> Option<String> {
    keys.get(kid).cloned()
}

/// Returns a copy of the cached keys, empty before the first fetch.
fn cached_keys() -> BTreeMap<String, String> {
    lock_cache()
        .as_ref()
        .map(|cache| cache.keys.clone())
        .unwrap_or_default()
}

/// Locks the JWKS cache, ignoring poisoning because the cache holds no invariant.
fn lock_cache() -> MutexGuard<'static, Option<KeyCache>> {
    KEY_CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "scoped_registry_token_tests.rs"]
mod tests;
