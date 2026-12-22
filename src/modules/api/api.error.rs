use thiserror::Error;

#[path = "api_error/body.rs"]
/// The JSON error body and the ids that tie it to the server logs.
mod body;
#[path = "api_error/code.rs"]
/// Stable error codes.
mod code;
#[path = "api_error/db_response.rs"]
/// The plain database error text and the server-side log of the driver error.
mod db_response;
#[path = "api_error/mapping.rs"]
/// The one mapping from an error to its status, code, message and log line.
mod mapping;
#[path = "api_error/rejection.rs"]
/// Gives the same JSON body to rejections that never reach `ApiError`.
mod rejection;
#[cfg(test)]
#[path = "api_error/tests.rs"]
mod tests;
#[path = "api_error/respond.rs"]
/// Turns an error into its response and log line.
mod respond;
#[path = "api_error/upstream.rs"]
/// Reads Auth Service refusals.
mod upstream;

pub(crate) use body::ErrorResponse;
pub(crate) use code::ErrorCode;
pub(crate) use rejection::error_body;
pub(crate) use upstream::{refused_credential, upstream_message};

#[derive(Debug, Error)]
/// Api error states used by the product API server.
pub enum ApiError {
    #[error("configuration error: {0}")]
    /// Configuration state for this API enum.
    Configuration(String),
    #[error("bad request: {0}")]
    /// Bad request state for this API enum.
    BadRequest(String),
    #[error("unauthorized")]
    /// The sign-in was checked and refused.
    Unauthorized,
    #[error("sign-in is missing")]
    /// The request has no `Authorization` header.
    CredentialMissing,
    #[error("unsupported authorization scheme")]
    /// The `Authorization` header is not a `Bearer` token.
    CredentialScheme,
    #[error("Auth Service refused the Registry service key")]
    /// The Registry's own service key is wrong; the caller is not at fault.
    ServiceKeyRejected,
    #[error("forbidden")]
    /// Forbidden state for this API enum.
    Forbidden,
    #[error("not found")]
    /// Not found state for this API enum.
    NotFound,
    #[error("conflict: {0}")]
    /// Conflict state for this API enum.
    Conflict(String),
    #[error("payload too large: {0}")]
    /// Payload-too-large state for this API enum.
    PayloadTooLarge(String),
    #[error("unprocessable: {0}")]
    /// Rejected-value state for this API enum.
    UnprocessableEntity(String),
    #[error("{0}")]
    /// The Flow preview cannot run; the text is written for the caller.
    FlowPreviewUnavailable(&'static str),
    #[error("application state lock is poisoned")]
    /// State poisoned state for this API enum.
    StatePoisoned,
    #[error(transparent)]
    /// Io state for this API enum.
    Io(#[from] std::io::Error),
    #[error(transparent)]
    /// Db state for this API enum.
    Db(#[from] postgres::Error),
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
