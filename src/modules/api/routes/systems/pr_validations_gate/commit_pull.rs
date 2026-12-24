//! Finds the open pull request that has a commit as its head, through the GitHub App.
use std::time::Duration;

use serde_json::{json, Value};
use tracing::field::Empty;

use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_error::GithubError,
    github_app_head_failure::HeadFailure,
    github_app_http::{app_jwt, send_json},
    github_app_token::installation_token,
    ApiError, AppState,
};

/// Time limit of one repository's lookup, token call and pull list call together. Short in tests.
const LOOKUP_LIMIT: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 15 });

/// Why the pull requests of a commit could not be read.
enum FetchFailure {
    /// The App is not installed on the repository; GitHub's text.
    NotInstalled(String),
    /// GitHub could not be asked.
    Github(HeadFailure),
    /// Our own fault: GitHub was never asked.
    Own(String),
}

/// GitHub's pull request list cannot be read.
#[derive(Debug, PartialEq)]
struct Unreadable(&'static str);

/// Returns the number of the one open pull request whose head is `sha`, as the GitHub App reports it.
/// `Ok(None)` when the App is off, GitHub answers 422, the App is not installed on the repository,
/// or no single open pull request has that head, so no approval carries over. `Err` when GitHub
/// could not be asked, so the caller must not read that as "no run". A user caller has no token
/// that proves a pull request, so this stands in for the number that a GitHub Actions token proves.
pub(super) async fn open_pull_with_head(
    state: &AppState,
    app: Option<&GithubAppConfig>,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<Option<u64>, ApiError> {
    match app {
        // The App check comes before the span, so an App that is off exports no empty span.
        Some(app) => traced_pulls(state, app, repository, repository_id, sha).await,
        None => Ok(None),
    }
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
    let span = tracing::Span::current();
    let fetched = tokio::time::timeout(
        LOOKUP_LIMIT,
        fetch_pulls(state, app, repository, repository_id, sha),
    )
    .await
    .unwrap_or_else(|_| {
        let message = format!("timed out after {} seconds", LOOKUP_LIMIT.as_secs());
        Err(FetchFailure::Github(HeadFailure::from(message)))
    });
    let pulls = match fetched {
        Ok(pulls) => pulls,
        Err(FetchFailure::NotInstalled(error)) => {
            span.record("error.type", "not_found");
            span.record("otel.status_code", "ERROR");
            span.record("otel.status_description", "not_found");
            tracing::warn!(
                repository,
                sha,
                error,
                "the GitHub App is not installed on the repository; the approval does not carry over"
            );
            return Ok(None);
        }
        Err(FetchFailure::Github(failure)) => {
            return Err(unavailable(&span, repository, sha, &failure))
        }
        Err(FetchFailure::Own(detail)) => {
            span.record("error.type", "configuration");
            span.record("otel.status_code", "ERROR");
            span.record("otel.status_description", "configuration");
            tracing::error!(repository, sha, error = %detail, "pull request lookup by commit failed");
            return Err(ApiError::Configuration(
                "pull request lookup by commit failed".to_string(),
            ));
        }
    };
    single_open_pull_with_head(&pulls, sha).map_err(|Unreadable(error)| {
        let failure = HeadFailure::from(error.to_string());
        unavailable(&span, repository, sha, &failure)
    })
}

/// Records a failed lookup on the span and builds the error for the client. The class names the cause.
fn unavailable(span: &tracing::Span, repository: &str, sha: &str, failure: &HeadFailure) -> ApiError {
    span.record("error.type", failure.class);
    span.record("otel.status_code", "ERROR");
    span.record("otel.status_description", failure.class);
    tracing::error!(
        repository,
        sha,
        error = %failure.message,
        "pull request lookup by commit failed"
    );
    ApiError::github_unavailable(
        failure.class,
        repository,
        format!("commit {sha}"),
    )
}

/// Reads the pull requests that contain the commit, with an installation token that can read them.
/// `FetchFailure::NotInstalled` when the App is not installed on the repository.
async fn fetch_pulls(
    state: &AppState,
    app: &GithubAppConfig,
    repository: &str,
    repository_id: &str,
    sha: &str,
) -> Result<Value, FetchFailure> {
    let repository_id: u64 = repository_id
        .parse()
        .map_err(|error| FetchFailure::Own(format!("{error}")))?;
    let jwt = app_jwt(app).map_err(FetchFailure::Own)?;
    let token = match installation_token(
        &state.client,
        &app.api_url,
        &jwt,
        repository,
        repository_id,
        json!({"pull_requests": "read"}),
    )
    .await
    {
        Ok(token) => token,
        Err(error) => {
            let failure = HeadFailure::token(error);
            return Err(if failure.class == "not_found" {
                FetchFailure::NotInstalled(failure.message)
            } else {
                FetchFailure::Github(failure)
            });
        }
    };
    let url = format!(
        "{}/repos/{repository}/commits/{sha}/pulls?per_page=100",
        app.api_url
    );
    pulls_answer(send_json(state.client.get(url).bearer_auth(token)).await).map_err(FetchFailure::Github)
}

/// GitHub answers 422 when the repository does not have the commit. That is a normal answer: no
/// pull request. Every other failure stays an error.
fn pulls_answer(answer: Result<Value, GithubError>) -> Result<Value, HeadFailure> {
    match answer {
        Err(error) if error.status == Some(422) => Ok(json!([])),
        Err(error) => Err(HeadFailure::pull(error)),
        Ok(pulls) => Ok(pulls),
    }
}

/// Keeps the open pull requests whose head is `sha`. Two such pull requests are ambiguous, so none counts.
/// An answer that cannot be read is an error, not "no pull request".
fn single_open_pull_with_head(pulls: &Value, sha: &str) -> Result<Option<u64>, Unreadable> {
    let pulls = pulls
        .as_array()
        .ok_or(Unreadable("the pull request list is not an array"))?;
    let mut numbers = Vec::new();
    for pull in pulls {
        let state = pull["state"]
            .as_str()
            .ok_or(Unreadable("a pull request has no state"))?;
        if state != "open" {
            continue;
        }
        let head = pull["head"]["sha"]
            .as_str()
            .ok_or(Unreadable("an open pull request has no head sha"))?;
        let number = pull["number"]
            .as_u64()
            .ok_or(Unreadable("an open pull request has no number"))?;
        if head == sha {
            numbers.push(number);
        }
    }
    Ok(match numbers.as_slice() {
        [number] => Some(*number),
        _ => None,
    })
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
        assert_eq!(single_open_pull_with_head(&pulls, SHA), Ok(Some(7)));
    }

    #[test]
    fn no_match_or_two_matches_do_not_count() {
        let none = json!([{"number": 9, "state": "open", "head": {"sha": "other"}}]);
        assert_eq!(single_open_pull_with_head(&none, SHA), Ok(None));
        let two = json!([
            {"number": 7, "state": "open", "head": {"sha": SHA}},
            {"number": 8, "state": "open", "head": {"sha": SHA}},
        ]);
        assert_eq!(single_open_pull_with_head(&two, SHA), Ok(None));
        let closed = json!([{"number": 3, "state": "closed"}]);
        assert_eq!(single_open_pull_with_head(&closed, SHA), Ok(None));
    }

    #[test]
    fn an_unreadable_answer_is_an_error_not_no_pull_request() {
        assert!(single_open_pull_with_head(&json!({}), SHA).is_err());
        let no_head = json!([{"number": 7, "state": "open"}]);
        assert!(single_open_pull_with_head(&no_head, SHA).is_err());
        let no_state = json!([{"number": 7, "head": {"sha": SHA}}]);
        assert!(single_open_pull_with_head(&no_state, SHA).is_err());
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
        for status in [Some(403), Some(404), Some(409), Some(500), None] {
            let failure = pulls_answer(answer(status)).err();
            assert_eq!(failure.map(|failure| failure.message), Some("failed".to_string()));
        }
    }
}
