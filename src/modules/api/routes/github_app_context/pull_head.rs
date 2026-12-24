use serde_json::json;
use tracing::field::Empty;

use crate::modules::api::service::ApiError;

use super::github_app_auth::GithubAppConfig;
use super::github_app_head_failure::{record, HeadFailure};
use super::github_app_http::{app_jwt, send_json};
use super::github_app_token::installation_token;

/// Returns the head commit of a pull request, read through the GitHub App. `Ok(None)` when the App
/// is off, when the App lacks the permission, or when GitHub does not find the App installation or
/// the pull request. `Err` when GitHub could not be asked, so the caller must not read that as
/// "no run". `Err` also when this side sets the lookup up wrong, before GitHub is asked.
pub(crate) async fn pull_request_head(
    client: &reqwest::Client,
    app: Option<&GithubAppConfig>,
    repository: &str,
    repository_id: &str,
    pr_number: u64,
) -> Result<Option<String>, ApiError> {
    // The App check comes before the span, so an App that is off exports no empty span.
    match app {
        Some(app) => {
            // Our own fault: GitHub is never asked, so the answer must not blame GitHub.
            let prepared = repository_id
                .parse::<u64>()
                .map_err(|error| error.to_string())
                .and_then(|_| app_jwt(app));
            if let Err(error) = prepared {
                let pr_number = i64::try_from(pr_number).unwrap_or(i64::MAX);
                tracing::info_span!(
                    "pull_request_head",
                    repository = %repository,
                    pr_number,
                    error.type = "configuration",
                    otel.status_code = "ERROR",
                    otel.status_description = "configuration"
                )
                .in_scope(|| {
                    tracing::error!(
                        repository,
                        pr_number,
                        error = %error,
                        "pull request head lookup failed before GitHub was asked"
                    );
                });
                return Err(ApiError::Configuration(
                    "pull request head lookup failed".to_string(),
                ));
            }
            match traced_head(client, app, repository, repository_id, pr_number).await {
                Ok(head) => Ok(Some(head)),
                Err(failure)
                    if matches!(failure.class, "not_found" | "permission_missing") =>
                {
                    Ok(None)
                }
                Err(failure) => Err(ApiError::github_unavailable(
                    failure.class,
                    repository,
                    format!("pull request {pr_number}"),
                )),
            }
        }
        None => Ok(None),
    }
}

/// Reads the head inside the `pull_request_head` span and records a failure on it.
// pr_number as i64: tracing-opentelemetry exports unsigned fields as strings, breaking numeric TraceQL.
#[tracing::instrument(
    name = "pull_request_head",
    skip_all,
    fields(repository = %repository, pr_number = i64::try_from(pr_number).unwrap_or(i64::MAX), error.type = Empty, otel.status_code = Empty, otel.status_description = Empty)
)]
pub(crate) async fn traced_head(
    client: &reqwest::Client,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    pr_number: u64,
) -> Result<String, HeadFailure> {
    let head = fetch_head(client, app, repository, repository_id, pr_number).await;
    head.inspect_err(|failure| record(failure, repository, pr_number))
}

/// Reads the pull request head with an installation token that can read pull requests.
async fn fetch_head(
    client: &reqwest::Client,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    pr_number: u64,
) -> Result<String, HeadFailure> {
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
    .await
    .map_err(HeadFailure::token)?;
    let pull = send_json(
        client
            .get(format!(
                "{}/repos/{repository}/pulls/{pr_number}",
                app.api_url
            ))
            .bearer_auth(token),
    )
    .await
    .map_err(HeadFailure::pull)?;
    pull["head"]["sha"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| HeadFailure::from("pull request response has no head sha".to_string()))
}
