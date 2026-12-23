use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use super::github_app_auth::GithubAppConfig;

/// (App id, `api_url`, `repository_id`, permissions JSON).
pub(super) type CacheKey = (String, String, u64, String);
/// Key to (token, `expires_at`).
type TokenCache = HashMap<CacheKey, (String, Timestamp)>;

/// Process-wide installation token cache.
static TOKENS: OnceLock<Mutex<TokenCache>> = OnceLock::new();
/// A cached token is reused only while more than this time is left before it expires.
const SAFETY_MARGIN: SignedDuration = SignedDuration::from_mins(5);

/// Locks the token cache; a poisoned lock still yields the map.
fn tokens() -> MutexGuard<'static, TokenCache> {
    TOKENS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// The cache key of one token: the App id, the API URL, the repository id and the permissions.
pub(super) fn cache_key(
    app: &GithubAppConfig,
    repository_id: u64,
    permissions: &Value,
) -> CacheKey {
    (
        app.app_id.clone(),
        app.api_url.clone(),
        repository_id,
        permissions.to_string(),
    )
}

/// The cached token for the key, when it is still valid beyond the safety margin.
pub(super) fn cached_token(key: &CacheKey) -> Option<String> {
    let now = Timestamp::now();
    tokens()
        .get(key)
        .filter(|(_, expires_at)| expires_at.duration_since(now) > SAFETY_MARGIN)
        .map(|(token, _)| token.clone())
}

/// Stores a token and drops the entries that have already expired.
pub(super) fn store(key: CacheKey, token: String, expires_at: Timestamp) {
    let mut cache = tokens();
    cache.retain(|_, (_, expiry)| *expiry > Timestamp::now());
    cache.insert(key, (token, expires_at));
}

/// Drops every entry that holds this token, so the next lookup mints a new one.
pub(super) fn evict(token: &str) {
    tokens().retain(|_, (cached, _)| cached != token);
}

/// Whether the cache holds an entry for the key, valid or not. Test support only.
#[cfg(test)]
pub(crate) fn cache_holds(app: &GithubAppConfig, repository_id: u64, permissions: &Value) -> bool {
    tokens().contains_key(&cache_key(app, repository_id, permissions))
}
