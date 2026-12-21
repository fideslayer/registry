use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

#[path = "api_error/db_response.rs"]
/// The plain database error text and the server-side log of the driver error.
mod db_response;
#[cfg(test)]
#[path = "api_error/db_response_tests.rs"]
mod db_response_tests;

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
    /// Unauthorized state for this API enum.
    Unauthorized,
    #[error("forbidden")]
    /// Forbidden state for this API enum.
    Forbidden,
    #[error("not found")]
    /// Not found state for this API enum.
    NotFound,
    #[error("repository not found or GitHub App not installed")]
    /// A missing repository and an uninstalled App give this same answer, so neither leaks.
    RepositoryNotAvailable,
    #[error("GitHub App is off")]
    /// The GitHub App is not configured on this server, so the lookup cannot run.
    GithubAppOff,
    #[error("GitHub request failed: {0}")]
    /// GitHub answered a lookup call with an error or an unexpected body.
    GithubUnavailable(String),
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

#[derive(Debug, Serialize)]
/// Error response data used by the product API server.
struct ErrorResponse {
    /// Error value for this API data type.
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::BadRequest(_) | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound | Self::RepositoryNotAvailable => StatusCode::NOT_FOUND,
            Self::GithubUnavailable(_) => StatusCode::BAD_GATEWAY,
            Self::GithubAppOff => StatusCode::SERVICE_UNAVAILABLE,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Configuration(_)
            | Self::StatePoisoned
            | Self::Io(_)
            | Self::Db(_)
            | Self::Migration(_)
            | Self::Http(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let error = match &self {
            Self::Db(error) => db_response::plain_message(error),
            _ => self.to_string(),
        };
        (status, Json(ErrorResponse { error }))
            .into_response()
    }
}
