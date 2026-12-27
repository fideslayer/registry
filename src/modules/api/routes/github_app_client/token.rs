use std::collections::HashMap;
use tracing::field::Empty;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::{json, Value};

use super::github_app_error::GithubError;
use super::github_app_http::send_json;

/// (`api_url`, `repository_id`, permissions JSON) to (token, `expires_at`).
type TokenCache = HashMap<(String, u64, String), (String, Timestamp)>;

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

/// Exchanges the App JWT for an installation token scoped to one repository and permissions.
/// The token is cached until shortly before its `expires_at`.
// shortcut: a token revoked before expiry keeps failing until it expires; evict on 401 if that happens.
// Its own span, so the token calls never leave their method or status on the caller's span.
#[tracing::instrument(name = "github_app_token", skip_all, fields(http.request.method = Empty, http.response.status_code = Empty))]
pub(crate) async fn installation_token(
    client: &reqwest::Client,
    api_url: &str,
    jwt: &str,
    repository: &str,
    repository_id: u64,
    permissions: Value,
) -> Result<String, GithubError> {
    let key = (api_url.to_string(), repository_id, permissions.to_string());
    let now = Timestamp::now();
    let cached = tokens()
        .get(&key)
        .filter(|(_, expires_at)| expires_at.duration_since(now) > SAFETY_MARGIN)
        .map(|(token, _)| token.clone());
    if let Some(token) = cached {
        return Ok(token);
    }
    let installation = send_json(
        client
            .get(format!("{api_url}/repos/{repository}/installation"))
            .bearer_auth(jwt),
    )
    .await?;
    let installation_id = installation["id"]
        .as_u64()
        .ok_or_else(|| "installation response has no id".to_string())?;
    let scope = json!({"repository_ids": [repository_id], "permissions": permissions});
    let access = send_json(
        client
            .post(format!(
                "{api_url}/app/installations/{installation_id}/access_tokens"
            ))
            .bearer_auth(jwt)
            .json(&scope),
    )
    .await?;
    let token = access["token"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "access token response has no token".to_string())?;
    // A response without a parsable expires_at is used once and not cached.
    if let Some(expires_at) = access["expires_at"]
        .as_str()
        .and_then(|value| value.parse::<Timestamp>().ok())
    {
        let mut cache = tokens();
        cache.retain(|_, (_, expiry)| *expiry > now);
        cache.insert(key, (token.clone(), expires_at));
    }
    Ok(token)
}
