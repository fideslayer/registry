use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use super::user_management::AuthenticatedPrincipal;
use super::user_management_settings::UserManagementSettings;
use super::{bearer_token, ApiError};

/// Minimum wait between JWKS fetch attempts, so unknown `kid` values cannot force a fetch per request.
///
/// Behaviour this causes: after a key rotation, a token whose `kid` is new is refused with 401 for up to
/// this long, because the last fetch was within the wait and the new key is not cached yet. After a
/// failed fetch, the wait is the same: requests in it answer 503 (`TokenCheck`) instead of retrying.
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(30);

/// Longest a fetched JWKS is trusted, so a key that Auth Service removes stops working within one token lifetime.
///
/// Behaviour this causes: once the last successful fetch is older than this, every scoped token is
/// checked against a fresh fetch. If Auth Service's JWKS endpoint is down at that point, the checks
/// answer 503 (`TokenCheck`) until a fetch succeeds. Cached keys are not used past this age.
const KEY_TTL: Duration = Duration::from_secs(600);

/// Clock skew tolerated on `exp` and `nbf`, so a token issued by a clock a few seconds ahead still works.
const CLOCK_LEEWAY: Duration = Duration::from_secs(30);

/// Longest one Auth Service or JWKS request may take, so a hung Auth Service cannot hold the fetch lock or a request for long.
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(5);

/// Public keys from the last JWKS fetch, keyed by `kid`.
struct KeyCache {
    /// When the keys were last fetched successfully; `None` before the first success.
    fetched_at: Option<Instant>,
    /// When the JWKS was last fetched, successfully or not.
    attempted_at: Instant,
    /// Base64url Ed25519 public keys by `kid`.
    keys: BTreeMap<String, String>,
    /// Whether the last fetch attempt failed, so an unknown `kid` means an outage, not a bad token.
    failed: bool,
}

/// Process-wide JWKS cache, refreshed when a token names an unknown `kid`.
static KEY_CACHE: Mutex<Option<KeyCache>> = Mutex::new(None);

/// Serializes JWKS fetches, so concurrent requests with an unknown `kid` or on an expired cache share one fetch.
static FETCH_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Environment settings for the scoped token. Any missing value disables the scoped path.
///
/// `iss` and `aud` are compared exactly. The config values lose trailing slashes, but token claims are
/// not changed: Auth Service must issue `iss` and `aud` without a trailing slash, or the token is refused.
pub(crate) struct ScopedTokenConfig {
    /// Expected `iss`: the Auth Service origin, such as `https://auth.example.test`.
    issuer: String,
    /// JWKS endpoint that lists the Auth Service public keys.
    jwks_url: String,
    /// Expected `aud`: this registry's own public URL, such as `https://registry.example.test`.
    audience: String,
}

impl ScopedTokenConfig {
    /// Reads the scoped token settings, or `None` when any of them is unset.
    fn from_env() -> Option<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds the config from `lookup`. `API_BASE_URL` has no default here: when it is unset,
    /// the scoped path refuses every scoped token instead of guessing an audience.
    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let read = |key: &str| {
            lookup(key)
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
pub(crate) struct ScopedClaims {
    /// User id of the token holder.
    pub(crate) sub: String,
    /// Workspace the token was issued for.
    pub(crate) workspace_id: String,
}

/// JWKS document from Auth Service. Entries stay raw so one unreadable key cannot fail the set.
#[derive(Deserialize)]
struct JwkSet {
    /// Public keys, possibly more than one during a rotation.
    keys: Vec<serde_json::Value>,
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
    /// Algorithm the key is for, when Auth Service sets it. Must be `EdDSA` if present.
    #[serde(default)]
    alg: Option<String>,
    /// Key use, when Auth Service sets it. Must be `sig` if present.
    #[serde(rename = "use", default)]
    key_use: Option<String>,
}

/// Role map that Auth Service returns for one user id.
#[derive(Deserialize)]
struct WorkspaceRolesResponse {
    /// Roles keyed by workspace id.
    workspace_roles: BTreeMap<String, String>,
}

/// Returns the subject of a valid scoped registry token for `workspace_id`.
///
/// Returns `Ok(None)` when the bearer is not an `EdDSA` token, so the caller keeps the Auth Service path.
pub(crate) async fn verified_subject(
    headers: &HeaderMap,
    client: &reqwest::Client,
    workspace_id: &str,
) -> Result<Option<String>, ApiError> {
    let Some(claims) = verified_claims(headers, client).await? else {
        return Ok(None);
    };
    subject_in_workspace(claims, workspace_id).map(Some)
}

/// Rejects a request whose bearer is a scoped registry token that fails verification.
///
/// Checks the signature, audience and expiry once. Returns `Ok(())` for a valid scoped token and for a
/// bearer that is not a scoped token, which keeps its own authentication path.
pub(crate) async fn reject_invalid_scoped_token(
    headers: &HeaderMap,
    client: &reqwest::Client,
) -> Result<(), ApiError> {
    verified_claims(headers, client).await.map(|_claims| ())
}

/// Outcome of checking a verified scoped token against one Workspace.
pub(crate) enum TokenWorkspace {
    /// The token was issued for the Workspace; carries the token subject.
    InWorkspace(String),
    /// The token is valid but was issued for another Workspace.
    OtherWorkspace,
}

/// Returns the verified scoped token of `headers` as a [`TokenWorkspace`] for `workspace_id`.
///
/// A token of another Workspace is a normal answer here, not an error. Bad signatures, audiences
/// and expiry still fail with `Unauthorized`. Returns `Ok(None)` for other bearer tokens.
pub(crate) async fn verified_workspace_token(
    headers: &HeaderMap,
    client: &reqwest::Client,
    workspace_id: &str,
) -> Result<Option<TokenWorkspace>, ApiError> {
    let Some(claims) = verified_claims(headers, client).await? else {
        return Ok(None);
    };
    Ok(Some(token_workspace(claims, workspace_id)))
}

/// Tells whether `claims` were issued for `workspace_id`, and returns the subject when they were.
fn token_workspace(claims: ScopedClaims, workspace_id: &str) -> TokenWorkspace {
    if claims.workspace_id != workspace_id {
        return TokenWorkspace::OtherWorkspace;
    }
    TokenWorkspace::InWorkspace(claims.sub)
}

/// Returns the subject of `claims` when the token was issued for `workspace_id`.
fn subject_in_workspace(claims: ScopedClaims, workspace_id: &str) -> Result<String, ApiError> {
    match token_workspace(claims, workspace_id) {
        TokenWorkspace::InWorkspace(subject) => Ok(subject),
        TokenWorkspace::OtherWorkspace => {
            tracing::warn!("scoped registry token is for another workspace");
            Err(ApiError::Unauthorized)
        }
    }
}

/// Builds the principal of a valid scoped registry token, limited to the token's workspace.
///
/// Roles come from Auth Service, asked with the service key and the token subject. The token
/// itself is never sent to Auth Service. Returns `Ok(None)` for other bearer tokens.
pub(crate) async fn scoped_principal(
    headers: &HeaderMap,
    client: &reqwest::Client,
    settings: &UserManagementSettings,
) -> Result<Option<AuthenticatedPrincipal>, ApiError> {
    let Some(claims) = verified_claims(headers, client).await? else {
        return Ok(None);
    };
    let roles = workspace_roles_for(client, settings, &claims.sub).await?;
    principal_from_claims(claims, roles).map(Some)
}

/// Builds the principal from verified `claims` and the Auth Service role map. Refuses a token
/// whose user holds no role in the token workspace, such as a removed member.
fn principal_from_claims(
    claims: ScopedClaims,
    roles: BTreeMap<String, String>,
) -> Result<AuthenticatedPrincipal, ApiError> {
    let token_roles: BTreeMap<String, String> = roles
        .into_iter()
        .filter(|(workspace_id, _)| *workspace_id == claims.workspace_id)
        .collect();
    if token_roles.is_empty() {
        tracing::warn!("scoped registry token holder has no role in the token workspace");
        return Err(ApiError::Unauthorized);
    }
    Ok(AuthenticatedPrincipal {
        user_id: claims.sub.clone(),
        auth0_sub: claims.sub,
        email: None,
        email_verified: false,
        workspace_ids: vec![claims.workspace_id],
        workspace_roles: token_roles,
        client_id: None,
        credential_type: Some("registry_token".to_string()),
    })
}

/// Verifies the bearer of `headers` as a scoped token, using the configured settings.
async fn verified_claims(
    headers: &HeaderMap,
    client: &reqwest::Client,
) -> Result<Option<ScopedClaims>, ApiError> {
    let Ok(token) = bearer_token(headers) else {
        return Ok(None);
    };
    let Some(config) = ScopedTokenConfig::from_env() else {
        return verify_disabled(token);
    };
    verify_token(token, &config, client).await
}

/// Rejects an `EdDSA` bearer when the scoped path is not configured, and passes other tokens on.
fn verify_disabled(token: &str) -> Result<Option<ScopedClaims>, ApiError> {
    match decode_header(token) {
        Ok(header) if header.alg == Algorithm::EdDSA => {
            tracing::warn!("scoped registry token presented but its settings are incomplete");
            Err(ApiError::Unauthorized)
        }
        _ => Ok(None),
    }
}

/// Verifies a token against `config` and the JWKS. Returns `Ok(None)` for non-`EdDSA` tokens.
async fn verify_token(
    token: &str,
    config: &ScopedTokenConfig,
    client: &reqwest::Client,
) -> Result<Option<ScopedClaims>, ApiError> {
    let Ok(token_header) = decode_header(token) else {
        tracing::debug!("bearer is not a JWT; using the Auth Service path");
        return Ok(None);
    };
    if token_header.alg != Algorithm::EdDSA {
        return Ok(None);
    }
    let kid = token_header.kid.ok_or(ApiError::Unauthorized)?;
    let public_key = public_key_for_kid(client, &config.jwks_url, &kid).await?;
    verify_claims(token, &public_key, config)
        .inspect_err(|_error| {
            tracing::warn!(kid = %kid, "scoped registry token rejected");
        })
        .map(Some)
}

/// Returns the public key for `kid`, fetching the JWKS again when the key is unknown.
async fn public_key_for_kid(
    client: &reqwest::Client,
    jwks_url: &str,
    kid: &str,
) -> Result<String, ApiError> {
    if let Some(key) = cached_key(kid) {
        return Ok(key);
    }
    let _fetch = FETCH_LOCK.lock().await;
    // Another request may have fetched while this one waited for the lock.
    if let Some(key) = cached_key(kid) {
        return Ok(key);
    }
    if !may_attempt() {
        return Err(if last_attempt_failed() {
            ApiError::TokenCheck
        } else {
            ApiError::Unauthorized
        });
    }
    match fetch_keys(client, jwks_url).await {
        Ok(keys) => {
            let found = key_for_kid(&keys, kid);
            record_attempt(Some(keys));
            found.ok_or_else(|| {
                tracing::warn!(kid = %kid, "scoped registry token names an unknown kid");
                ApiError::Unauthorized
            })
        }
        Err(error) => {
            record_attempt(None);
            Err(error)
        }
    }
}

/// Asks Auth Service for the workspace roles of `user_id`, with the service key.
async fn workspace_roles_for(
    client: &reqwest::Client,
    settings: &UserManagementSettings,
    user_id: &str,
) -> Result<BTreeMap<String, String>, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = client
        .post(format!("{}/v1/workspace-roles", settings.auth_service_url))
        .header("X-Auth-Service-Key", &settings.auth_service_api_key)
        .headers(trace_headers)
        .timeout(UPSTREAM_TIMEOUT)
        .json(&serde_json::json!({ "user_id": user_id }))
        .send()
        .await
        .map_err(upstream_failed)?;
    let status = response.status();
    if !status.is_success() {
        return Err(upstream_failed(format!("Auth Service answered {status}")));
    }
    response
        .json::<WorkspaceRolesResponse>()
        .await
        .map(|body| body.workspace_roles)
        .map_err(upstream_failed)
}

/// Returns the cached key for `kid` while the last successful fetch is within `KEY_TTL`.
fn cached_key(kid: &str) -> Option<String> {
    cached_key_at(kid, Instant::now())
}

/// [`cached_key`] as seen at `now`.
fn cached_key_at(kid: &str, now: Instant) -> Option<String> {
    lock_cache().as_ref().and_then(|entry| {
        let fetched_at = entry.fetched_at?;
        (now.saturating_duration_since(fetched_at) < KEY_TTL)
            .then(|| key_for_kid(&entry.keys, kid))
            .flatten()
    })
}

/// Reports whether enough time passed since the last fetch attempt to try again.
fn may_attempt() -> bool {
    may_attempt_at(Instant::now())
}

/// [`may_attempt`] as seen at `now`.
fn may_attempt_at(now: Instant) -> bool {
    lock_cache()
        .as_ref()
        .is_none_or(|entry| now.saturating_duration_since(entry.attempted_at) >= MIN_REFRESH_INTERVAL)
}

/// Records a fetch attempt. Keys are replaced on success and kept, with the old success time, on failure.
fn record_attempt(keys: Option<BTreeMap<String, String>>) {
    let now = Instant::now();
    let failed = keys.is_none();
    let mut cache = lock_cache();
    let previous = cache.take();
    let (fetched_at, keys) = match (keys, previous) {
        (Some(keys), _) => (Some(now), keys),
        (None, Some(entry)) => (entry.fetched_at, entry.keys),
        (None, None) => (None, BTreeMap::new()),
    };
    *cache = Some(KeyCache {
        fetched_at,
        attempted_at: now,
        keys,
        failed,
    });
}

/// Reports whether the last JWKS fetch attempt failed.
fn last_attempt_failed() -> bool {
    lock_cache().as_ref().is_some_and(|entry| entry.failed)
}

/// Fetches the Ed25519 public keys from the JWKS endpoint. Upstream failures are logged here
/// and reported as `TokenCheck`, so no upstream text reaches a client.
async fn fetch_keys(
    client: &reqwest::Client,
    jwks_url: &str,
) -> Result<BTreeMap<String, String>, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = client
        .get(jwks_url)
        .headers(trace_headers)
        .timeout(UPSTREAM_TIMEOUT)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status);
    let body = match response {
        Ok(response) => response.bytes().await,
        Err(error) => Err(error),
    }
    .map_err(|error| {
        tracing::error!(error = %error, "scoped registry token JWKS fetch failed");
        ApiError::TokenCheck
    })?;
    parse_ed25519_keys(&body).map_err(|error| {
        tracing::error!(error = %error, "scoped registry token JWKS is not valid JSON");
        ApiError::TokenCheck
    })
}

/// Logs an Auth Service or JWKS failure and returns the error that tells the client the token could not be checked.
fn upstream_failed(error: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %error, "scoped registry token check failed upstream");
    ApiError::TokenCheck
}

/// Returns the Ed25519 keys of a JWKS body, skipping every entry that is not a readable OKP/Ed25519
/// signing key. An `alg` or `use` that is set must say `EdDSA` or `sig`; an absent one is accepted.
fn parse_ed25519_keys(body: &[u8]) -> Result<BTreeMap<String, String>, serde_json::Error> {
    let set: JwkSet = serde_json::from_slice(body)?;
    Ok(set
        .keys
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Jwk>(value).ok())
        .filter(|jwk| jwk.kty == "OKP" && jwk.crv == "Ed25519")
        .filter(|jwk| jwk.alg.as_deref().is_none_or(|alg| alg == "EdDSA"))
        .filter(|jwk| jwk.key_use.as_deref().is_none_or(|key_use| key_use == "sig"))
        .map(|jwk| (jwk.kid, jwk.x))
        .collect())
}

/// Checks signature, issuer, audience and expiry, then returns the claims.
fn verify_claims(
    token: &str,
    public_key: &str,
    config: &ScopedTokenConfig,
) -> Result<ScopedClaims, ApiError> {
    let key = DecodingKey::from_ed_components(public_key).map_err(|_error| ApiError::Unauthorized)?;
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.leeway = CLOCK_LEEWAY.as_secs();
    validation.validate_nbf = true;
    validation.set_issuer(&[config.issuer.as_str()]);
    validation.set_audience(&[config.audience.as_str()]);
    validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
    decode::<ScopedClaims>(token, &key, &validation)
        .map(|data| data.claims)
        .map_err(|_error| ApiError::Unauthorized)
}

/// Returns the public key for `kid` from a key map.
fn key_for_kid(keys: &BTreeMap<String, String>, kid: &str) -> Option<String> {
    keys.get(kid).cloned()
}

/// Locks the JWKS cache, ignoring poisoning because the cache holds no invariant.
fn lock_cache() -> MutexGuard<'static, Option<KeyCache>> {
    KEY_CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Serializes the tests that set the scoped token environment or use `KEY_CACHE`, and clears the cache
/// for each. `cargo test` runs every test in one process, so they share both; nextest runs each test
/// in its own process, which hides that. Hold the returned guard for the whole test.
#[cfg(test)]
pub(crate) async fn process_state_guard() -> tokio::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    let guard = LOCK
        .get_or_init(|| tokio::sync::Mutex::new(()))
        .lock()
        .await;
    *lock_cache() = None;
    guard
}

#[cfg(test)]
#[path = "scoped_registry_token_tests.rs"]
mod tests;
