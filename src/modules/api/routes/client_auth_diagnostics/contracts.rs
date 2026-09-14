use serde::Deserialize;
use uuid::Uuid;

#[path = "purpose.rs"]
/// Defines the bounded token-purpose classification.
mod purpose;
pub(super) use purpose::TokenPurpose;

use crate::modules::api::service::ApiError;

/// Maximum JSON body accepted by the client-auth diagnostics endpoint.
pub(crate) const MAX_DIAGNOSTIC_BODY_BYTES: usize = 1024;

/// Strict, non-extensible diagnostic fields that are safe to write to application logs.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClientAuthDiagnostic {
    /// Auth0 OAuth failure category, mapped by the browser rather than copied from an error message.
    pub(crate) failure: ClientAuthFailure,
    /// Auth0 tenant/custom domain hostname only; URLs, ports, and query strings are rejected.
    pub(crate) auth0_domain: String,
    /// HTTP response status when Auth0 returned a response; omitted for browser/network failures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) http_status: Option<u16>,
    /// Client-reported token purpose; absent for older clients.
    #[serde(default)]
    pub(crate) token_purpose: Option<TokenPurpose>,
    /// Client-generated correlation only, never proof of identity or provider transaction.
    #[serde(default)]
    #[schema(value_type = Option<String>, format = "uuid")]
    pub(crate) correlation_id: Option<Uuid>,
}

impl ClientAuthDiagnostic {
    /// Enforces the narrow event schema before it reaches structured logs.
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        if !super::policy::valid_auth0_domain(&self.auth0_domain)
            || self.http_status.is_some_and(|status| !(100..=599).contains(&status))
        {
            return Err(ApiError::BadRequest("invalid client-auth diagnostic".to_string()));
        }
        Ok(())
    }
}

/// Fixed OAuth/browser failure classifications allowed in a diagnostic event.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ClientAuthFailure {
    /// Auth0 rejected the client/application authorization.
    UnauthorizedClient,
    /// Auth0 denied the requested authorization.
    AccessDenied,
    /// Auth0 rejected an OAuth grant.
    InvalidGrant,
    /// Browser session requires user authentication.
    LoginRequired,
    /// Browser session requires consent.
    ConsentRequired,
    /// Browser session requires user interaction.
    InteractionRequired,
    /// Browser could not receive an Auth0 response.
    NetworkError,
    /// Browser timed out before receiving an Auth0 response.
    Timeout,
    /// Browser observed an unmapped failure without forwarding its text.
    Unknown,
}

impl ClientAuthFailure {
    /// Returns the stable structured log value for this failure category.
    pub(super) const fn as_str(&self) -> &'static str {
        match self {
            Self::UnauthorizedClient => "unauthorized_client",
            Self::AccessDenied => "access_denied",
            Self::InvalidGrant => "invalid_grant",
            Self::LoginRequired => "login_required",
            Self::ConsentRequired => "consent_required",
            Self::InteractionRequired => "interaction_required",
            Self::NetworkError => "network_error",
            Self::Timeout => "timeout",
            Self::Unknown => "unknown",
        }
    }
}
