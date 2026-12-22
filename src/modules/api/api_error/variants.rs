use thiserror::Error;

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
    #[error("unauthorized")]
    /// The request has no `Authorization` header.
    CredentialMissing,
    #[error("unauthorized")]
    /// The `Authorization` header is not a `Bearer` token.
    CredentialScheme,
    #[error("Auth Service refused the Registry service key")]
    /// The Registry's own service key is wrong; the caller is not at fault.
    ServiceKeyRejected,
    #[error("Auth Service or a sign-in setting is unavailable")]
    /// The sign-in could not be checked because of a server fault.
    SignInUnavailable,
    #[error("forbidden")]
    /// The signed artifact link is wrong or expired.
    LinkInvalid,
    #[error("forbidden")]
    /// Forbidden state for this API enum.
    Forbidden,
    #[error("not found")]
    /// Not found state for this API enum.
    NotFound(super::Resource),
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
    #[error("the record is saved, but the validation check was not updated; call again to retry")]
    /// The "not applicable" record is stored, but GitHub did not get the check.
    CheckNotUpdated,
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
