use axum::{
    http::{header, HeaderValue, StatusCode},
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
#[path = "api_error/telemetry_refusal.rs"]
/// What a refused browser telemetry request tells its caller.
mod telemetry_refusal;
pub use telemetry_refusal::{RateLimit, Refusal};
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
    #[error(transparent)]
    /// Rate-limited state for this API enum.
    TooManyRequests(RateLimit),
    #[error("too many requests: the daily telemetry limit of this server is reached. Retry in {0} seconds.")]
    /// A browser telemetry batch that the daily record cap drops whole; holds the seconds to wait.
    TelemetryDailyCap(u64),
    #[error("bad request: client telemetry must not include cookies. Send the request without them.")]
    /// A browser telemetry request that carries cookies.
    TelemetryCookie,
    #[error(transparent)]
    /// A browser telemetry batch that breaks its schema or bounds.
    InvalidTelemetry(Refusal),
    #[error("bad request: the telemetry body could not be read. Send the batch again.")]
    /// A browser telemetry body that did not arrive whole.
    TelemetryBodyUnread,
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

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let trace_id = trace_code();
        let status = match &self {
            Self::BadRequest(_)
            | Self::ArtifactPathOutside
            | Self::AmbiguousRecords
            | Self::RecordedRepository(_)
            | Self::TelemetryCookie
            | Self::InvalidTelemetry(_)
            | Self::TelemetryBodyUnread
            | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden | Self::SignedLinkRefused => StatusCode::FORBIDDEN,
            Self::TooManyRequests(_) | Self::TelemetryDailyCap(_) => StatusCode::TOO_MANY_REQUESTS,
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
        let retry_after = match &self {
            Self::TooManyRequests(limit) => Some(limit.retry_after_secs),
            Self::TelemetryDailyCap(seconds) => Some(*seconds),
            _ => None,
        };
        let error = match &self {
            Self::Db(error) => db_response::plain_message(error, &trace_id),
            Self::DbRead(error) => db_response::plain_read_message(error, &trace_id),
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
        let mut response = (status, Json(ErrorResponse { error, trace_id })).into_response();
        if let Some(seconds) = retry_after {
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}
