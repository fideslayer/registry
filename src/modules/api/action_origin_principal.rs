use super::action_origin::{ActorNames, WriteOrigin, safe_client};
use crate::modules::api::service::mcp_context::GatewayPrincipal;

impl WriteOrigin {
    /// Builds the origin from a verified gateway context (v1 contexts carry unknown facts).
    pub(crate) fn from_gateway(principal: &GatewayPrincipal) -> Self {
        Self {
            channel: principal.channel.to_string(),
            credential_type: principal.credential_type.to_string(),
            client: principal.client.clone(),
            actor: principal.actor.to_string(),
            names: ActorNames {
                subject: principal.subject_name.clone(),
                client: principal.client_name.clone(),
            },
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
            names: ActorNames::default(),
        }
    }

    /// The origin and subject for an MCP write, from the verified principal when there is one.
    pub(crate) fn for_principal(principal: Option<&GatewayPrincipal>) -> (Self, String) {
        principal.map_or_else(
            || (Self::unknown(), "-".to_string()),
            |principal| (Self::from_gateway(principal), principal.user_id.clone()),
        )
    }
}
