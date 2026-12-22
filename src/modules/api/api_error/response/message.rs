use super::{db_response, ApiError};

/// The text of a server fault that names no internal detail.
pub(super) const SERVER_FAULT: &str = "Something went wrong on our side. Try again in a few minutes. If it keeps failing, contact support with the trace_id.";
/// The text for a refused credential.
const SIGN_IN_REFUSED: &str = "Your sign-in was not accepted. Sign in again, then retry.";

impl ApiError {
    /// The text a caller may read. Clients match the `bad request: ` prefix, so it stays.
    pub(super) fn client_message(&self) -> String {
        let text = match self {
            Self::BadRequest(_)
            | Self::Conflict(_)
            | Self::PayloadTooLarge(_)
            | Self::UnprocessableEntity(_)
            | Self::FlowPreviewUnavailable(_)
            | Self::CheckNotUpdated => return self.to_string(),
            Self::NotFound(resource) => {
                let words = resource.words();
                return format!("We could not find that {words}. Check the address or ID, then try again.");
            }
            Self::LinkInvalid => {
                "This link is not valid or it expired. Open the artifact again from the Run."
            }
            Self::Serde(_) => "Some data could not be read. Try again. If it keeps failing, contact support with the trace_id.",
            Self::Unauthorized => SIGN_IN_REFUSED,
            Self::CredentialMissing => {
                "This request has no sign-in. Sign in, or send `Authorization: Bearer <token>`."
            }
            Self::CredentialScheme => {
                "The Authorization header must use the Bearer scheme: `Authorization: Bearer <token>`."
            }
            Self::ServiceKeyRejected | Self::SignInUnavailable => {
                "We could not check your sign-in because of a problem on our side. Try again in a few minutes, or contact support with the trace_id."
            }
            Self::Forbidden => "You do not have access to this. Ask a Workspace owner for access.",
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
