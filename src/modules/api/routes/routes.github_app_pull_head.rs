use serde_json::json;
use tracing::{field::Empty, Span};

use super::github_app_auth::GithubAppConfig;
use super::github_app_http::{app_jwt, send_json};
use super::github_app_token::installation_token;

/// Returns the head commit of a pull request, read through the GitHub App.
/// `None` when the App is off or any GitHub call fails, so no approval carries over.
// pr_number as i64: tracing-opentelemetry exports unsigned fields as strings, breaking numeric TraceQL.
#[tracing::instrument(
    skip_all,
    fields(repository = %repository, pr_number = i64::try_from(pr_number).unwrap_or(i64::MAX), otel.status_code = Empty, otel.status_description = Empty)
)]
pub(crate) async fn pull_request_head(
    client: &reqwest::Client,
    app: Option<&GithubAppConfig>,
    repository: &str,
    repository_id: &str,
    pr_number: u64,
) -> Option<String> {
    let app = app?;
    match fetch_head(client, app, repository, repository_id, pr_number).await {
        Ok(head) => Some(head),
        Err(error) => {
            let span = Span::current();
            span.record("otel.status_code", "ERROR");
            span.record("otel.status_description", error.as_str());
            tracing::error!(
                repository,
                pr_number,
                error = %error,
                "GitHub pull request head lookup failed; the approval does not carry over"
            );
            None
        }
    }
}

/// Reads the pull request head with an installation token that can read pull requests.
async fn fetch_head(
    client: &reqwest::Client,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    pr_number: u64,
) -> Result<String, String> {
    let repository_id: u64 = repository_id.parse().map_err(|error| format!("{error}"))?;
    let jwt = app_jwt(app)?;
    let token = installation_token(
        client,
        &app.api_url,
        &jwt,
        repository,
        repository_id,
        json!({"pull_requests": "read"}),
    )
    .await?;
    let pull = send_json(
        client
            .get(format!(
                "{}/repos/{repository}/pulls/{pr_number}",
                app.api_url
            ))
            .bearer_auth(token),
    )
    .await?;
    pull["head"]["sha"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "pull request response has no head sha".to_string())
}
