use jiff::Timestamp;
use serde_json::{json, Value};

use super::github_app_auth::GithubAppConfig;
use super::github_app_error::GithubError;
use super::github_app_http::send_json;
use super::github_app_token_cache::{cache_key, cached_token, evict, store};

/// Serializes token mints, so concurrent misses share one mint. Mints are rare (about one per key
/// per hour), so one lock for every key costs little.
static MINTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Exchanges the App JWT for an installation token scoped to one repository and permissions.
/// The token is cached until shortly before its `expires_at`, per App id and API URL.
pub(crate) async fn installation_token(
    client: &reqwest::Client,
    app: &GithubAppConfig,
    jwt: &str,
    repository: &str,
    repository_id: u64,
    permissions: Value,
) -> Result<String, GithubError> {
    let key = cache_key(app, repository_id, &permissions);
    if let Some(token) = cached_token(&key) {
        return Ok(token);
    }
    // A miss waits for any mint in progress, then reuses the token that mint cached.
    let _mint = MINTS.lock().await;
    if let Some(token) = cached_token(&key) {
        return Ok(token);
    }
    let api_url = &app.api_url;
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
        store(key, token.clone(), expires_at);
    }
    Ok(token)
}

/// Sends a GitHub REST request with an installation token. A 401 means GitHub no longer accepts
/// the token (it was revoked, or the App was reinstalled or re-permissioned), so the token is
/// evicted and the next call mints a new one.
pub(crate) async fn send_with_token(
    token: &str,
    request: reqwest::RequestBuilder,
) -> Result<Value, GithubError> {
    let answer = send_json(request.bearer_auth(token)).await;
    if matches!(&answer, Err(error) if error.status == Some(401)) {
        evict(token);
    }
    answer
}
