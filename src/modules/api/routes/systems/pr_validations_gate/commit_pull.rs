//! Finds the open pull request that has a commit as its head, through the GitHub App.
use serde_json::{json, Value};
use tracing::field::Empty;

use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_error::GithubError,
    github_app_http::{app_jwt, send_json},
    github_app_token::installation_token,
    ApiError, AppState,
};

/// Returns the number of the one open pull request whose head is `sha`, as the GitHub App reports it.
/// `Ok(None)` when the App is off or no single open pull request has that head, so no approval
/// carries over. `Err` when a GitHub call fails: a failed call is not an answer that no pull request
/// exists. A user caller has no token that proves a pull request, so this stands in for the number
/// that a GitHub Actions token proves.
pub(super) async fn open_pull_with_head(
    state: &AppState,
    app: Option<&GithubAppConfig>,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<Option<u64>, ApiError> {
    // The App check comes before the span, so an App that is off exports no empty span.
    let Some(app) = app else { return Ok(None) };
    traced_pulls(state, app, repository, repository_id, sha).await
}

/// Reads the pull requests inside the `open_pull_with_head` span and records a failure on it.
#[tracing::instrument(
    name = "open_pull_with_head",
    skip_all,
    fields(repository = %repository, error.type = Empty, otel.status_code = Empty, otel.status_description = Empty)
)]
async fn traced_pulls(
    state: &AppState,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<Option<u64>, ApiError> {
    match fetch_pulls(state, app, repository, repository_id, sha).await {
        Ok(pulls) => Ok(single_open_pull_with_head(&pulls, sha)),
        Err(error) => {
            let span = tracing::Span::current();
            span.record("error.type", "github_error");
            span.record("otel.status_code", "ERROR");
            span.record("otel.status_description", "github_error");
            tracing::error!(
                repository,
                sha,
                error = %error,
                "pull request lookup by commit failed; the verdict lookup stops"
            );
            Err(error)
        }
    }
}

/// Reads the pull requests that contain the commit, with an installation token that can read them.
async fn fetch_pulls(
    state: &AppState,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<Value, ApiError> {
    let upstream = |error: &dyn std::fmt::Display| ApiError::Upstream(error.to_string());
    let repository_id: u64 = repository_id.parse().map_err(|error| upstream(&error))?;
    let jwt = app_jwt(app).map_err(|error| upstream(&error))?;
    let token = installation_token(
        &state.client,
        &app.api_url,
        &jwt,
        repository,
        repository_id,
        json!({"pull_requests": "read"}),
    )
    .await
    .map_err(|error| upstream(&error))?;
    let url = format!(
        "{}/repos/{repository}/commits/{sha}/pulls?per_page=100",
        app.api_url
    );
    pulls_answer(send_json(state.client.get(url).bearer_auth(token)).await)
}

/// GitHub answers 422 when the repository does not have the commit. That is a normal answer: no
/// pull request. Every other failure stays an error.
fn pulls_answer(answer: Result<Value, GithubError>) -> Result<Value, ApiError> {
    match answer {
        Err(error) if error.status == Some(422) => Ok(json!([])),
        Err(error) => Err(ApiError::Upstream(error.message)),
        Ok(pulls) => Ok(pulls),
    }
}

/// Keeps the open pull requests whose head is `sha`. Two such pull requests are ambiguous, so none counts.
fn single_open_pull_with_head(pulls: &Value, sha: &str) -> Option<u64> {
    let mut numbers = pulls.as_array()?.iter().filter_map(|pull| {
        let open = pull["state"] == "open" && pull["head"]["sha"] == sha;
        open.then(|| pull["number"].as_u64()).flatten()
    });
    let number = numbers.next()?;
    numbers.next().is_none().then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn one_open_pull_with_the_head_counts() {
        let pulls = json!([
            {"number": 3, "state": "closed", "head": {"sha": SHA}},
            {"number": 7, "state": "open", "head": {"sha": SHA}},
            {"number": 9, "state": "open", "head": {"sha": "other"}},
        ]);
        assert_eq!(single_open_pull_with_head(&pulls, SHA), Some(7));
    }

    #[test]
    fn no_match_or_two_matches_do_not_count() {
        let none = json!([{"number": 9, "state": "open", "head": {"sha": "other"}}]);
        assert_eq!(single_open_pull_with_head(&none, SHA), None);
        let two = json!([
            {"number": 7, "state": "open", "head": {"sha": SHA}},
            {"number": 8, "state": "open", "head": {"sha": SHA}},
        ]);
        assert_eq!(single_open_pull_with_head(&two, SHA), None);
        assert_eq!(single_open_pull_with_head(&json!({}), SHA), None);
    }

    #[test]
    fn an_unknown_commit_is_a_normal_answer_and_a_failure_is_not() {
        let answer = |status| {
            Err(GithubError {
                status,
                message: "failed".to_string(),
            })
        };
        assert_eq!(pulls_answer(answer(Some(422))).ok(), Some(json!([])));
        for status in [Some(403), Some(404), Some(500), None] {
            let error = pulls_answer(answer(status)).expect_err("a failed call is an error");
            assert!(matches!(&error, ApiError::Upstream(text) if text.as_str() == "failed"), "{error}");
        }
    }
}
