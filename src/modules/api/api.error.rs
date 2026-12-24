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

#[derive(Debug, Error)]
/// Api error states used by the product API server.
pub enum ApiError {
    #[error("configuration error: {0}")]
    /// Configuration state for this API enum.
    Configuration(String),
    #[error("bad request: {0}")]
    /// Bad request state for this API enum.
    BadRequest(String),
    #[error("bad request: more than one linked repository has a not-applicable record for this commit; repository_id is required")]
    /// The commit has not-applicable records in more than one linked repository.
    AmbiguousRecords,
    #[error("unauthorized: the sign-in is missing, expired or not accepted. Sign in again, then retry.")]
    /// Unauthorized state for this API enum.
    Unauthorized,
    #[error("forbidden: your role does not allow this action. Ask a workspace owner for access.")]
    /// Forbidden state for this API enum.
    Forbidden,
    #[error("forbidden: the signed link is invalid or expired. Ask for a new link.")]
    /// A signed artifact link that is bad, expired or malformed, so a new link is the fix.
    SignedLinkRefused,
    #[error("not found: the item does not exist, was deleted or is not visible to you. Check the id, then retry.")]
    /// Not found state for this API enum.
    NotFound,
    #[error(transparent)]
    /// Rate-limited state for this API enum.
    TooManyRequests(RateLimit),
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
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let trace_id = trace_code();
        let status = match &self {
            Self::BadRequest(_)
            | Self::AmbiguousRecords
            | Self::TelemetryCookie
            | Self::InvalidTelemetry(_)
            | Self::TelemetryBodyUnread
            | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden | Self::SignedLinkRefused => StatusCode::FORBIDDEN,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::TokenCheck => StatusCode::SERVICE_UNAVAILABLE,
            Self::Configuration(_)
            | Self::StatePoisoned
            | Self::Io(_)
            | Self::Db(_)
            | Self::DbRead(_)
            | Self::Migration(_)
            | Self::Http(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let retry_after = match &self {
            Self::TooManyRequests(limit) => Some(limit.retry_after_secs),
            _ => None,
        };
        let error = match &self {
            Self::Db(error) => db_response::plain_message(error, &trace_id),
            Self::DbRead(error) => db_response::plain_read_message(error, &trace_id),
            _ if status.is_server_error() => {
                tracing::error!(trace_id = %trace_id, cause = %self, "request failed");
                match self {
                    Self::TokenCheck => TOKEN_CHECK_MESSAGE,
                    _ => SERVER_ERROR_MESSAGE,
                }
                .to_string()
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
