use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use opentelemetry::trace::{TraceContextExt, TraceId};
use serde::Serialize;
use thiserror::Error;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::modules::api::service::github_app_head_failure::{FailureClass, HeadFailure};

#[path = "api_error/db_response.rs"]
/// The plain database error text and the server-side log of the driver error.
mod db_response;
#[cfg(test)]
#[path = "api_error/db_response_tests.rs"]
mod db_response_tests;
#[cfg(test)]
#[path = "api_error/error_body_tests.rs"]
mod error_body_tests;

/// Why GitHub could not answer about a commit.
#[derive(Debug, Clone, Copy)]
pub enum GithubCause {
    /// GitHub refused the App a token or the permission.
    PermissionMissing,
    /// GitHub did not find the repository for the App.
    NotFound,
    /// GitHub gave no usable answer.
    NoAnswer,
}

/// A GitHub lookup that failed: the cause, the repository, and what was asked about.
#[derive(Debug)]
pub struct GithubFailure {
    /// Why GitHub could not answer.
    cause: GithubCause,
    /// Full name of the repository that failed.
    repository: String,
    /// What was asked about; goes to the log only.
    detail: String,
    /// True when the caller may have chosen another linked repository by `repository_id`, so the
    /// client text says that such a lookup does not ask about this repository.
    other_repository_hint: bool,
}

#[derive(Debug)]
/// A linked repository whose stored GitHub id is not a number, so GitHub was never asked.
pub struct RepositoryLink {
    /// Full name of the linked repository; the client text names it.
    repository: String,
    /// The cause, with the stored id; goes to the log only.
    detail: String,
}

#[derive(Debug)]
/// What the client and the log learn about a refused or failed operator cleanup.
pub struct CleanupFailure {
    /// HTTP status of the answer.
    status: StatusCode,
    /// Text for the client.
    message: String,
    /// Detail for the server log. It never holds a secret.
    cause: String,
}

#[derive(Debug, Error)]
/// Api error states used by the product API server.
pub enum ApiError {
    #[error("configuration error: {0}")]
    /// Configuration state for this API enum.
    Configuration(String),
    #[error("bad request: {0}")]
    /// Bad request state for this API enum.
    BadRequest(String),
    #[error("bad request: more than one linked repository has a not-applicable record that passes this commit; repository_id is required")]
    /// The commit has not-applicable records in more than one linked repository.
    AmbiguousRecords,
    #[error("bad request: the System links to too many GitHub repositories to search for this commit, and repository_id {0} has a recorded not-applicable decision for it; repository_id is required")]
    /// Above the search limit, one linked repository has a recorded decision for the commit, so the
    /// caller must name that repository. The GitHub repository id is the only field.
    RecordedRepository(String),
    #[error("unauthorized: the sign-in is missing, expired or not accepted. Sign in again, then retry.")]
    /// Unauthorized state for this API enum.
    Unauthorized,
    #[error("{}", .0.message)]
    /// A refusal or failure of the operator cleanup route, with its own status and message.
    OperatorCleanup(CleanupFailure),
    #[error("forbidden: your role does not allow this action. Ask a workspace owner for access.")]
    /// Forbidden state for this API enum.
    Forbidden,
    #[error("bad request: the artifact path must stay inside the artifacts directory.")]
    /// An artifact path that climbs out of the artifacts directory, refused before any file read.
    ArtifactPathOutside,
    #[error("forbidden: the signed link is invalid or expired. Ask for a new link.")]
    /// A signed artifact link that is bad, expired or malformed, so a new link is the fix.
    SignedLinkRefused,
    #[error("not found: the item does not exist, was deleted or is not visible to you. Check the id, then retry.")]
    /// Not found state for this API enum.
    NotFound,
    #[error("conflict: {0}")]
    /// Conflict state for this API enum.
    Conflict(String),
    #[error("conflict: a Run without a result cannot be reviewed pass: submit the result first, then review the Run")]
    /// A ready `local_agent` Run has no submitted result yet, so a pass review must wait for it.
    ResultNotSubmitted,
    #[error("conflict: a Run without a result cannot be reviewed pass: wait until the Run finishes, then review the Run")]
    /// The Run has not finished yet, so a pass review must wait for it.
    RunNotFinished,
    #[error("conflict: a Run without a result cannot be reviewed pass: start the Run first, let it finish, then review the Run")]
    /// The Run was never started, so it has no result to review as a pass.
    RunNotStarted,
    #[error("payload too large: {0}")]
    /// Payload-too-large state for this API enum.
    PayloadTooLarge(String),
    #[error("unprocessable: {0}")]
    /// Rejected-value state for this API enum.
    UnprocessableEntity(String),
    #[error("application state lock is poisoned")]
    /// State poisoned state for this API enum.
    StatePoisoned,
    #[error(transparent)]
    /// Io state for this API enum.
    Io(#[from] std::io::Error),
    #[error(transparent)]
    /// Db state for this API enum.
    Db(#[from] postgres::Error),
    #[error("could not check the token")]
    /// Auth Service or JWKS failed, so the token could not be checked.
    TokenCheck,
    #[error("stored data could not be decoded: {0}")]
    /// A stored row does not decode. The client is not at fault and sees no decode text.
    StoredData(serde_json::Error),
    #[error("github unavailable ({:?}) for {}: {}", .0.cause, .0.repository, .0.detail)]
    /// GitHub could not be asked about a commit, so the answer is unknown and not "no run".
    GitHubUnavailable(GithubFailure),
    #[error("GitHub App setup is wrong: {0}")]
    /// Our own GitHub App setup is wrong, so GitHub was never asked. A retry does not help.
    GithubSetup(String),
    #[error("linked repository {} has a stored GitHub id that is not valid: {}", .0.repository, .0.detail)]
    /// A stored GitHub id of a linked repository is not a number, so GitHub was never asked. A retry does not help.
    RepositoryLink(RepositoryLink),
    #[error("database read failed")]
    /// A failed read, so the client hears that the data could not be read.
    DbRead(postgres::Error),
    #[error("database migration failed: {0}")]
    /// Migration state for this API enum.
    Migration(String),
    #[error(transparent)]
    /// Serde state for this API enum.
    Serde(#[from] serde_json::Error),
    #[error(transparent)]
    /// Http state for this API enum.
    Http(#[from] reqwest::Error),
}

/// The text a client gets for a server failure that is not a database failure. It names no URL, path or config key.
const SERVER_ERROR_MESSAGE: &str =
    "The server could not finish your request. Try again later, or contact support.";

/// The text a client gets when Auth Service or its JWKS cannot check a token.
const TOKEN_CHECK_MESSAGE: &str =
    "The server could not check the token. Try again shortly, or contact support.";

/// The text a client gets when our own GitHub App setup is wrong. It says the fault is ours.
const GITHUB_SETUP_MESSAGE: &str =
    "The server cannot ask GitHub because its own GitHub App setup is wrong. The fault is ours and a retry does not help. Contact support with the trace code.";

/// The client text for a linked repository whose stored GitHub id is not a number. It names the repository.
fn repository_link_message(repository: &str) -> String {
    format!("The stored GitHub id of the linked repository {repository} is not valid. A retry does not help. Link the repository again, or contact support with the trace code.")
}

/// The text a client gets when GitHub refuses the App the pull request read permission.
const GITHUB_PERMISSION_MESSAGE: &str = "GitHub refused the FidesLayer App a token to read pull requests. Wait some minutes and retry. If it fails again, an owner of the GitHub organization must check that the App permission for pull requests is accepted and that the App can use this repository.";

/// The text a client gets when GitHub does not find the repository for the App.
const GITHUB_NOT_FOUND_MESSAGE: &str = "GitHub did not find this repository for the FidesLayer App. An owner of the GitHub organization must check that the App is installed on it.";

/// The text a client gets when GitHub gives no usable answer about a commit.
const GITHUB_NO_ANSWER_MESSAGE: &str = "GitHub gave no usable answer about this commit or its pull request. Check githubstatus.com, then retry. If it fails again, contact support.";

/// The client text for a GitHub failure: what to do for this cause, and which repository failed.
fn github_unavailable_message(cause: GithubCause, repository: &str, other_repository_hint: bool) -> String {
    let text = match cause {
        GithubCause::PermissionMissing => GITHUB_PERMISSION_MESSAGE,
        GithubCause::NotFound => GITHUB_NOT_FOUND_MESSAGE,
        GithubCause::NoAnswer => GITHUB_NO_ANSWER_MESSAGE,
    };
    let hint = if other_repository_hint {
        " A lookup with the repository_id of another linked repository does not ask about it."
    } else {
        ""
    };
    format!("{text} The failed repository is {repository}.{hint}")
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
/// Body of every failed API response: a message for the client and a trace code for support.
pub(crate) struct ErrorResponse {
    /// Plain-language message that says what failed and what to do next.
    error: String,
    /// Trace code of this error, which a support request can quote to find the server log.
    trace_id: String,
}

/// The request's trace id, or a new random code when telemetry gives the request no trace.
fn trace_code() -> String {
    let trace_id = Span::current().context().span().span_context().trace_id();
    if trace_id == TraceId::INVALID {
        uuid::Uuid::new_v4().simple().to_string()
    } else {
        trace_id.to_string()
    }
}

impl ApiError {
    /// The status and the log cause of an operator cleanup failure, for a caller that must reword its message.
    pub(crate) fn cleanup_status_and_cause(&self) -> Option<(StatusCode, String)> {
        match self {
            Self::OperatorCleanup(failure) => Some((failure.status, failure.cause.clone())),
            _ => None,
        }
    }

    /// Builds a cleanup refusal or failure: `message` is for the client, `cause` for the log.
    pub(crate) fn cleanup(status: StatusCode, message: impl Into<String>, cause: impl std::fmt::Display) -> Self {
        Self::OperatorCleanup(CleanupFailure { status, message: message.into(), cause: cause.to_string() })
    }

    /// Marks a failed database read, so the client hears that the data could not be read.
    pub(crate) const fn read(error: postgres::Error) -> Self {
        Self::DbRead(error)
    }

    /// The one place that turns a failed head or pull request lookup into the client error.
    pub(crate) fn head_failure(
        failure: &HeadFailure,
        repository: &str,
        detail: String,
        other_repository_hint: bool,
    ) -> Self {
        let cause = match failure.class {
            FailureClass::PermissionMissing => GithubCause::PermissionMissing,
            FailureClass::NotFound => GithubCause::NotFound,
            FailureClass::GithubError => GithubCause::NoAnswer,
            FailureClass::Configuration => {
                return Self::GithubSetup(format!("{detail}: {}", failure.message));
            }
            FailureClass::RepositoryIdNotANumber => {
                return Self::RepositoryLink(RepositoryLink {
                    repository: repository.to_string(),
                    detail: format!("{detail}: {}", failure.message),
                });
            }
        };
        Self::GitHubUnavailable(GithubFailure {
            cause,
            repository: repository.to_string(),
            detail,
            other_repository_hint,
        })
    }
}

/// Logs a refusal or failure of the operator cleanup route with the trace code that the client gets.
fn log_cleanup(status: StatusCode, trace_id: &str, cause: &str) {
    if status.is_server_error() {
        tracing::error!(trace_id = %trace_id, cause = %cause, "operator cleanup failed");
    } else {
        tracing::warn!(trace_id = %trace_id, status = status.as_u16(), cause = %cause, "operator cleanup refused");
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let trace_id = trace_code();
        let status = match &self {
            Self::BadRequest(_)
            | Self::ArtifactPathOutside
            | Self::AmbiguousRecords
            | Self::RecordedRepository(_)
            | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::OperatorCleanup(failure) => failure.status,
            Self::Forbidden | Self::SignedLinkRefused => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_)
            | Self::ResultNotSubmitted
            | Self::RunNotFinished
            | Self::RunNotStarted => StatusCode::CONFLICT,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::TokenCheck | Self::GitHubUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Configuration(_)
            | Self::GithubSetup(_)
            | Self::RepositoryLink(_)
            | Self::StatePoisoned
            | Self::Io(_)
            | Self::Db(_)
            | Self::DbRead(_)
            | Self::Migration(_)
            | Self::Http(_)
            | Self::StoredData(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let error = match &self {
            Self::Db(error) => db_response::plain_message(error, &trace_id),
            Self::DbRead(error) => db_response::plain_read_message(error, &trace_id),
            Self::OperatorCleanup(failure) => {
                log_cleanup(status, &trace_id, &failure.cause);
                failure.message.clone()
            }
            _ if status.is_server_error() => {
                tracing::error!(trace_id = %trace_id, cause = %self, "request failed");
                match &self {
                    Self::TokenCheck => TOKEN_CHECK_MESSAGE.to_string(),
                    Self::GithubSetup(_) => GITHUB_SETUP_MESSAGE.to_string(),
                    Self::RepositoryLink(link) => repository_link_message(&link.repository),
                    Self::GitHubUnavailable(failure) => github_unavailable_message(
                        failure.cause,
                        &failure.repository,
                        failure.other_repository_hint,
                    ),
                    _ => SERVER_ERROR_MESSAGE.to_string(),
                }
            }
            _ => self.to_string(),
        };
        (status, Json(ErrorResponse { error, trace_id })).into_response()
    }
}
