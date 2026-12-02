use reqwest::header::{ACCEPT, USER_AGENT};
use serde_json::{json, Value};

use super::github_app_auth::{app_jwt, GithubAppConfig};
use super::github_app_check_body::{check_run_body, PendingCheck};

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

/// Exchanges the App JWT for an installation token and creates the check run.
pub(crate) async fn post_check_run(
    client: &reqwest::Client,
    app: &GithubAppConfig,
    check: &PendingCheck,
) -> Result<(), String> {
    let jwt = app_jwt(app)?;
    let api = &app.api_url;
    let repository = &check.repository;
    let installation = send_json(
        client
            .get(format!("{api}/repos/{repository}/installation"))
            .bearer_auth(&jwt),
    )
    .await?;
    let installation_id = installation["id"]
        .as_u64()
        .ok_or_else(|| "installation response has no id".to_string())?;
    let access = send_json(
        client
            .post(format!(
                "{api}/app/installations/{installation_id}/access_tokens"
            ))
            .bearer_auth(&jwt)
            .json(&json!({})),
    )
    .await?;
    let token = access["token"]
        .as_str()
        .ok_or_else(|| "access token response has no token".to_string())?;
    send_json(
        client
            .post(format!("{api}/repos/{repository}/check-runs"))
            .bearer_auth(token)
            .json(&check_run_body(check)),
    )
    .await?;
    Ok(())
}
