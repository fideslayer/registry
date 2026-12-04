use serde_json::{json, Value};

use super::github_app_http::send_json;

/// Exchanges the App JWT for an installation token scoped to one repository and permissions.
pub(crate) async fn installation_token(
    client: &reqwest::Client,
    api_url: &str,
    jwt: &str,
    repository: &str,
    repository_id: u64,
    permissions: Value,
) -> Result<String, String> {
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
    access["token"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "access token response has no token".to_string())
}
