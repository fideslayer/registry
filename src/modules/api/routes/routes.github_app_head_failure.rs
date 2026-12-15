use tracing::Span;

use super::github_app_error::GithubError;

/// A failed pull request head lookup: a bounded `error.type` class and the raw error text.
pub(crate) struct HeadFailure {
    /// `permission_missing`, `not_found` or `github_error`.
    pub(crate) class: &'static str,
    /// The raw error text; logged once in the event, never put on the span.
    pub(crate) message: String,
}

impl HeadFailure {
    /// Classifies a failed installation token call: 403 or 422 means the App lacks `pull_requests: read`.
    // shortcut: a 403 from the installation lookup is classed like access_tokens; GitHub answers that lookup 404.
    pub(crate) fn token(error: GithubError) -> Self {
        let class = match error.status {
            Some(403 | 422) => "permission_missing",
            Some(404) => "not_found",
            _ => "github_error",
        };
        Self {
            class,
            message: error.message,
        }
    }

    /// Classifies a failed pull request call: 404 means no such pull request.
    pub(crate) fn pull(error: GithubError) -> Self {
        let class = if error.status == Some(404) {
            "not_found"
        } else {
            "github_error"
        };
        Self {
            class,
            message: error.message,
        }
    }
}

impl From<String> for HeadFailure {
    fn from(message: String) -> Self {
        Self {
            class: "github_error",
            message,
        }
    }
}

/// Records a failed lookup on the current `pull_request_head` span and logs it.
pub(crate) fn record(failure: &HeadFailure, repository: &str, pr_number: u64) {
    let span = Span::current();
    // i64 like the span field, so the event exports pr_number as a number.
    let pr_number = i64::try_from(pr_number).unwrap_or(i64::MAX);
    span.record("error.type", failure.class);
    if failure.class == "not_found" {
        tracing::warn!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub pull request head not found (App not installed on the repository, or no such pull request); the approval does not carry over"
        );
        return;
    }
    span.record("otel.status_code", "ERROR");
    span.record("otel.status_description", failure.class);
    if failure.class == "permission_missing" {
        tracing::error!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub App lacks the `pull_requests: read` permission; approval carry-over is off until it is granted"
        );
    } else {
        tracing::error!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub pull request head lookup failed; the approval does not carry over"
        );
    }
}
