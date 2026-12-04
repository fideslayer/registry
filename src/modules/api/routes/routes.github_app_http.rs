use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use reqwest::header::{ACCEPT, USER_AGENT};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use super::github_app_auth::GithubAppConfig;
use super::github_app_check_body::{check_run_body, PendingCheck};

/// Signs the short-lived App JWT with RS256. It is valid for nine minutes.
pub(crate) fn app_jwt(app: &GithubAppConfig) -> Result<String, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_secs();
    let claims = json!({"iat": now.saturating_sub(60), "exp": now + 540, "iss": app.app_id});
    let key =
        EncodingKey::from_rsa_pem(app.private_key.as_bytes()).map_err(|error| error.to_string())?;
    encode(&Header::new(Algorithm::RS256), &claims, &key).map_err(|error| error.to_string())
}

/// `User-Agent` that GitHub requires on every API request.
const USER_AGENT_VALUE: &str = "fideslayer-registry";

/// Sends one GitHub REST request and returns its JSON body.
async fn send_json(request: reqwest::RequestBuilder) -> Result<Value, String> {
    let response = request
        .header(USER_AGENT, USER_AGENT_VALUE)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| error.to_string())?;
    response
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json()
        .await
        .map_err(|error| error.to_string())
}

/// Exchanges the App JWT for a token scoped to the linked repository, then creates the check run.
pub(crate) async fn post_check_run(
    client: &reqwest::Client,
    api_url: &str,
    jwt: &str,
    check: &PendingCheck,
) -> Result<(), String> {
    let repository = &check.repository;
    let installation = send_json(
        client
            .get(format!("{api_url}/repos/{repository}/installation"))
            .bearer_auth(jwt),
    )
    .await?;
    let installation_id = installation["id"]
        .as_u64()
        .ok_or_else(|| "installation response has no id".to_string())?;
    let scope = json!({
        "repository_ids": [check.repository_id],
        "permissions": {"checks": "write"},
    });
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
        .ok_or_else(|| "access token response has no token".to_string())?;
    send_json(
        client
            .post(format!("{api_url}/repos/{repository}/check-runs"))
            .bearer_auth(token)
            .json(&check_run_body(check)),
    )
    .await?;
    Ok(())
}
