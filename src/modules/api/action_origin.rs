use serde::{Deserialize, Serialize};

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
    /// Display names from the signed context. Stored, never returned by the origin API.
    #[serde(skip)]
    pub(crate) names: ActorNames,
}

/// What an MCP client is called wherever a person sees it. A dynamically registered client picks its own
/// `client_name`, so that name is never stored or shown.
pub(crate) const THIRD_PARTY_MCP_CLIENT_LABEL: &str = "Third-party MCP client";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// Display text for who acted and which client acted. Null when the context did not carry it.
pub(crate) struct ActorNames {
    /// The signed-in person's name, from the Auth0 profile.
    pub(crate) subject: Option<String>,
    /// The fixed client label, for an agent. Never the client's own name.
    pub(crate) client: Option<String>,
}

impl ActorNames {
    /// The client text that is stored: the fixed label whenever a client name came with the write.
    pub(crate) fn client_label(&self) -> Option<String> {
        self.client
            .as_ref()
            .map(|_| THIRD_PARTY_MCP_CLIENT_LABEL.to_string())
    }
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
    /// The origin for a write whose path cannot tell how it arrived.
    pub(crate) fn unknown() -> Self {
        Self {
            channel: "unknown".to_string(),
            credential_type: "unknown".to_string(),
            client: "-".to_string(),
            actor: "unverified".to_string(),
            names: ActorNames::default(),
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

/// Maps a write channel to who acted: `agent` for MCP, `person` for UI or API, `None` when unknown.
pub(crate) fn actor_via(channel: &str) -> Option<&'static str> {
    match channel {
        "mcp" => Some("agent"),
        "ui" | "api" => Some("person"),
        _ => None,
    }
}
