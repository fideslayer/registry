use axum::http::StatusCode;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
/// Stable machine-readable error code. Branch on this, never on the `error` text.
pub(crate) enum ErrorCode {
    /// The request is not valid.
    BadRequest,
    /// The Flow instructions are longer than the visible-line budget.
    FlowInstructionsBudget,
    /// Stored or submitted data could not be read.
    InvalidData,
    /// The request has no `Authorization` header.
    CredentialMissing,
    /// The `Authorization` header is not a `Bearer` token.
    CredentialSchemeUnsupported,
    /// The credential was checked and refused.
    CredentialRejected,
    /// The sign-in could not be checked because of a server fault.
    SignInUnavailable,
    /// The signed artifact link is wrong or expired.
    LinkInvalid,
    /// The request signature is missing or wrong.
    SignatureRejected,
    /// The record is saved, but its validation check was not updated.
    CheckNotUpdated,
    /// The caller may not do this.
    Forbidden,
    /// Nothing exists at this address or ID.
    NotFound,
    /// The System has no link to this repository.
    RepositoryNotLinked,
    /// No Run records this commit.
    NoRun,
    /// The path does not support this HTTP method.
    MethodNotAllowed,
    /// The request conflicts with the current state.
    Conflict,
    /// The request body is too large.
    PayloadTooLarge,
    /// The request body is not JSON.
    UnsupportedMediaType,
    /// A value in the request is rejected.
    Unprocessable,
    /// The Flow preview cannot run now.
    FlowPreviewUnavailable,
    /// A server setting or background step failed.
    ConfigurationError,
    /// The server could not read or write its storage.
    StorageError,
    /// The database failed.
    DatabaseError,
    /// Another service failed.
    UpstreamError,
    /// Any other server fault.
    InternalError,
}

impl ErrorCode {
    /// The code of a rejection that carries only a status.
    pub(super) fn for_status(status: StatusCode) -> Self {
        match status {
            StatusCode::UNAUTHORIZED => Self::SignatureRejected,
            StatusCode::FORBIDDEN => Self::Forbidden,
            StatusCode::NOT_FOUND => Self::NotFound,
            StatusCode::METHOD_NOT_ALLOWED => Self::MethodNotAllowed,
            StatusCode::PAYLOAD_TOO_LARGE => Self::PayloadTooLarge,
            StatusCode::UNSUPPORTED_MEDIA_TYPE => Self::UnsupportedMediaType,
            StatusCode::UNPROCESSABLE_ENTITY => Self::Unprocessable,
            _ if status.is_server_error() => Self::InternalError,
            _ => Self::BadRequest,
        }
    }
}
