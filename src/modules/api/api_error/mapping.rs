use axum::http::StatusCode;

use super::{db_response, ApiError, ErrorCode};

/// The text of a server fault that names no internal detail.
pub(super) const SERVER_FAULT: &str = "Something went wrong on our side. Try again in a few minutes. If it keeps failing, contact support with the trace_id.";
/// The text for a refused credential.
pub(super) const SIGN_IN_REFUSED: &str =
    "Your sign-in was not accepted. Sign in again, then retry.";

impl ApiError {
    /// The HTTP status of this error.
    pub(super) const fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) | Self::Serde(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized
            | Self::CredentialMissing
            | Self::CredentialScheme
            | Self::ServiceKeyRejected => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Configuration(_)
            | Self::FlowPreviewUnavailable(_)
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
            Self::ServiceKeyRejected => ErrorCode::SignInUnavailable,
            Self::Forbidden => ErrorCode::Forbidden,
            Self::NotFound => ErrorCode::NotFound,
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

    /// The text a caller may read. Clients match the `bad request: ` prefix, so it stays.
    pub(crate) fn client_message(&self) -> String {
        let text = match self {
            Self::BadRequest(_)
            | Self::Conflict(_)
            | Self::PayloadTooLarge(_)
            | Self::UnprocessableEntity(_)
            | Self::FlowPreviewUnavailable(_) => return self.to_string(),
            Self::Serde(_) => "Some data could not be read. Check the request and try again.",
            Self::Unauthorized => SIGN_IN_REFUSED,
            Self::CredentialMissing => {
                "This request has no sign-in. Sign in, or send `Authorization: Bearer <token>`."
            }
            Self::CredentialScheme => {
                "The Authorization header must use the Bearer scheme: `Authorization: Bearer <token>`."
            }
            Self::ServiceKeyRejected => {
                "We could not check your sign-in because of a problem on our side. Try again in a few minutes, or contact support with the trace_id."
            }
            Self::Forbidden => "You do not have access to this. Ask a Workspace owner for access.",
            Self::NotFound => "We could not find that. Check the address or ID, then try again.",
            Self::Db(_) => db_response::DB_ERROR_MESSAGE,
            Self::Configuration(_)
            | Self::StatePoisoned
            | Self::Io(_)
            | Self::Migration(_)
            | Self::Http(_) => SERVER_FAULT,
        };
        text.to_string()
    }
}
