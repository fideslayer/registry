use std::num::ParseIntError;

use tracing::Span;

use super::github_app_error::GithubError;

/// The bounded cause of a failed pull request head lookup. `as_str` gives the `error.type` span value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailureClass {
    /// The App lacks `pull_requests: read`, so GitHub refused its token.
    PermissionMissing,
    /// GitHub did not find the repository for the App, or no such pull request.
    NotFound,
    /// GitHub gave no usable answer.
    GithubError,
    /// Our own setup is wrong, so GitHub was never asked.
    Configuration,
    /// A linked repository id is not a `u64`, so GitHub was never asked. The App setup is not at fault.
    RepositoryIdNotANumber,
}

impl FailureClass {
    /// The `error.type` value of the span, a bounded class name.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::PermissionMissing => "permission_missing",
            Self::NotFound => "not_found",
            Self::GithubError => "github_error",
            Self::Configuration => "configuration",
            Self::RepositoryIdNotANumber => "repository_id_not_a_number",
        }
    }
}

/// A failed pull request head lookup: a bounded class and the raw error text.
pub(crate) struct HeadFailure {
    /// The bounded cause of the failure.
    pub(crate) class: FailureClass,
    /// The raw error text; logged once in the event, never put on the span.
    pub(crate) message: String,
}

impl HeadFailure {
    /// A failure of our own setup, such as an unreadable App key.
    pub(crate) const fn own(message: String) -> Self {
        Self {
            class: FailureClass::Configuration,
            message,
        }
    }

    /// A linked repository id that does not parse as `u64`. The message names the id for the log.
    pub(crate) fn repository_id(repository_id: &str, error: &ParseIntError) -> Self {
        Self {
            class: FailureClass::RepositoryIdNotANumber,
            message: format!("repository id {repository_id:?} is not a number: {error}"),
        }
    }

    /// Classifies a failed installation token call: 401 means our App credential is wrong or expired,
    /// 403 or 422 means the App lacks `pull_requests: read`.
    // shortcut: a 403 from the installation lookup is classed like access_tokens; GitHub answers that lookup 404.
    pub(crate) fn token(error: GithubError) -> Self {
        let class = match error.status {
            Some(401) => FailureClass::Configuration,
            Some(403 | 422) => FailureClass::PermissionMissing,
            Some(404) => FailureClass::NotFound,
            _ => FailureClass::GithubError,
        };
        Self {
            class,
            message: error.to_string(),
        }
    }

    /// Classifies a failed pull request call: 404 means no such pull request.
    pub(crate) fn pull(error: GithubError) -> Self {
        let class = if error.status == Some(404) {
            FailureClass::NotFound
        } else {
            FailureClass::GithubError
        };
        Self {
            class,
            message: error.to_string(),
        }
    }
}

impl From<String> for HeadFailure {
    fn from(message: String) -> Self {
        Self {
            class: FailureClass::GithubError,
            message,
        }
    }
}

/// Records a failed lookup on the current `pull_request_head` span and logs it.
pub(crate) fn record(failure: &HeadFailure, repository: &str, pr_number: u64) {
    let span = Span::current();
    // i64 like the span field, so the event exports pr_number as a number.
    let pr_number = i64::try_from(pr_number).unwrap_or(i64::MAX);
    span.record("error.type", failure.class.as_str());
    if failure.class == FailureClass::NotFound {
        tracing::warn!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub pull request head not found (App not installed on the repository, or no such pull request); the approval does not carry over"
        );
        return;
    }
    span.record("otel.status_code", "ERROR");
    span.record("otel.status_description", failure.class.as_str());
    log_error(failure, repository, pr_number);
}

/// Logs a failure that sets the ERROR span status: missing permission, our own setup, or GitHub.
/// `NotFound` never reaches here from `record`, which logs it as a warning; it shares the GitHub message.
fn log_error(failure: &HeadFailure, repository: &str, pr_number: i64) {
    match failure.class {
        FailureClass::PermissionMissing => tracing::error!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub App lacks the `pull_requests: read` permission; approval carry-over is off until it is granted"
        ),
        FailureClass::Configuration => tracing::error!(
            repository,
            pr_number,
            error = %failure.message,
            "pull request head lookup failed on our own setup"
        ),
        FailureClass::RepositoryIdNotANumber => {
            log_repository_id_error(failure, repository, pr_number);
        }
        FailureClass::NotFound | FailureClass::GithubError => tracing::error!(
            repository,
            pr_number,
            error = %failure.message,
            "GitHub pull request head lookup failed; the head is not known"
        ),
    }
}

/// Logs a linked repository id that is not a number. The App setup is not at fault; GitHub was never asked.
fn log_repository_id_error(failure: &HeadFailure, repository: &str, pr_number: i64) {
    tracing::error!(
        repository,
        pr_number,
        error = %failure.message,
        "linked repository id is not a number; GitHub was not asked"
    );
}
