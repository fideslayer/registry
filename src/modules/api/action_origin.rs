use serde::{Deserialize, Serialize};

use super::service::mcp_context::GatewayPrincipal;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
/// How one write arrived: channel, credential type, client and derived actor.
pub(crate) struct WriteOrigin {
    /// `ui`, `mcp`, `api`, or `unknown`.
    pub(crate) channel: String,
    /// `session`, `mcp_oauth`, `api_token`, or `unknown`.
    pub(crate) credential_type: String,
    /// OAuth client id or API token id, or `-`.
    pub(crate) client: String,
    /// `person_verified` or `unverified`. Always `unverified` before the passkey slice.
    pub(crate) actor: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// The kind of record a write origin belongs to.
pub(crate) enum RecordType {
    /// A created Run.
    Run,
    /// A review recorded on a Run.
    RunReview,
    /// A created Report template.
    Report,
}

impl RecordType {
    /// Returns the stored `record_type` text.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::RunReview => "run_review",
            Self::Report => "report",
        }
    }
}

impl WriteOrigin {
    /// Builds the origin from a verified gateway context (v1 contexts carry unknown facts).
    pub(crate) fn from_gateway(principal: &GatewayPrincipal) -> Self {
        Self {
            channel: principal.channel.to_string(),
            credential_type: principal.credential_type.to_string(),
            client: principal.client.clone(),
            actor: principal.actor.to_string(),
        }
    }

    /// Builds the origin from the facts of a bearer token that Auth Service verified.
    pub(crate) fn from_bearer(credential_type: Option<&str>, client_id: Option<&str>) -> Self {
        let (channel, credential_type) = match credential_type {
            Some("session") => ("ui", "session"),
            Some("api_token") => ("api", "api_token"),
            _ => return Self::unknown(),
        };
        Self {
            channel: channel.to_string(),
            credential_type: credential_type.to_string(),
            client: safe_client(client_id),
            actor: "unverified".to_string(),
        }
    }

    /// The origin for a write whose path cannot tell how it arrived.
    pub(crate) fn unknown() -> Self {
        Self {
            channel: "unknown".to_string(),
            credential_type: "unknown".to_string(),
            client: "-".to_string(),
            actor: "unverified".to_string(),
        }
    }
}

/// Keeps a client id only when it uses the safe-character set, else returns `-`.
pub(crate) fn safe_client(value: Option<&str>) -> String {
    match value {
        Some(client) if is_safe_client(client) => client.to_string(),
        _ => "-".to_string(),
    }
}

/// Accepts `[A-Za-z0-9-_.:@|]` only, the same set the gateway headers use.
fn is_safe_client(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'@' | b'|')
        })
}
