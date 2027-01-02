use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// How one write arrived: channel, credential type, client and derived actor.
pub(crate) struct WriteOrigin {
    /// `ui`, `mcp`, `api`, or `unknown`.
    pub(crate) channel: String,
    /// `session`, `mcp_oauth`, `api_token`, `scoped_token`, or `unknown`.
    pub(crate) credential_type: String,
    /// OAuth client id or API token id, or `-`.
    pub(crate) client: String,
    /// `person_verified` or `unverified`. Always `unverified` before the passkey slice.
    pub(crate) actor: String,
    /// Display names from the signed context. Stored, never returned by the origin API, and not part
    /// of equality: the origin is the four facts above, whatever names came with them.
    #[serde(skip)]
    pub(crate) names: ActorNames,
}

#[expect(
    clippy::missing_trait_methods,
    reason = "Equality is the four stored facts; the default `ne` is sufficient"
)]
impl PartialEq for WriteOrigin {
    fn eq(&self, other: &Self) -> bool {
        self.channel == other.channel
            && self.credential_type == other.credential_type
            && self.client == other.client
            && self.actor == other.actor
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "Eq adds no methods; equality is defined by the four stored facts"
)]
impl Eq for WriteOrigin {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// Display text for who acted and which client acted. Null when the context did not carry it.
pub(crate) struct ActorNames {
    /// The signed-in person's name, from the Auth0 profile.
    pub(crate) subject: Option<String>,
    /// The fixed client label, for an agent. Never the client's own name.
    pub(crate) client: Option<String>,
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
    /// The origin for a write made with a scoped registry token from Auth Service, whose signature
    /// and workspace were verified.
    /// The actor stays `unverified`: a bearer token does not prove a person.
    pub(crate) fn scoped_token() -> Self {
        Self {
            channel: "api".to_string(),
            credential_type: "scoped_token".to_string(),
            client: "-".to_string(),
            actor: "unverified".to_string(),
            names: ActorNames::default(),
        }
    }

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
