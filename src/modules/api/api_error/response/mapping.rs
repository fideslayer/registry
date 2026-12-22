use axum::http::StatusCode;

use super::{ApiError, ErrorCode};

impl ApiError {
    /// The HTTP status of this error.
    pub(super) const fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized
            | Self::CredentialMissing
            | Self::CredentialScheme
            | Self::ServiceKeyRejected
            | Self::SignInUnavailable => StatusCode::UNAUTHORIZED,
            Self::Forbidden | Self::LinkInvalid => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Configuration(_)
            | Self::FlowPreviewUnavailable(_)
            | Self::CheckNotUpdated
            | Self::StatePoisoned
            | Self::Io(_)
            | Self::Db(_)
            | Self::Migration(_)
            | Self::Http(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The stable code of this error.
    pub(super) fn code(&self) -> ErrorCode {
        match self {
            Self::BadRequest(message) if message.starts_with("flow_instructions_budget:") => {
                ErrorCode::FlowInstructionsBudget
            }
            Self::BadRequest(_) => ErrorCode::BadRequest,
            Self::Serde(_) => ErrorCode::InvalidData,
            Self::Unauthorized => ErrorCode::CredentialRejected,
            Self::CredentialMissing => ErrorCode::CredentialMissing,
            Self::CredentialScheme => ErrorCode::CredentialSchemeUnsupported,
            Self::ServiceKeyRejected | Self::SignInUnavailable => ErrorCode::SignInUnavailable,
            Self::LinkInvalid => ErrorCode::LinkInvalid,
            Self::CheckNotUpdated => ErrorCode::CheckNotUpdated,
            Self::Forbidden => ErrorCode::Forbidden,
            Self::NotFound(_) => ErrorCode::NotFound,
            Self::Conflict(_) => ErrorCode::Conflict,
            Self::PayloadTooLarge(_) => ErrorCode::PayloadTooLarge,
            Self::UnprocessableEntity(_) => ErrorCode::Unprocessable,
            Self::FlowPreviewUnavailable(_) => ErrorCode::FlowPreviewUnavailable,
            Self::Configuration(_) | Self::Migration(_) => ErrorCode::ConfigurationError,
            Self::Io(_) => ErrorCode::StorageError,
            Self::Db(_) => ErrorCode::DatabaseError,
            Self::Http(_) => ErrorCode::UpstreamError,
            Self::StatePoisoned => ErrorCode::InternalError,
        }
    }
}
