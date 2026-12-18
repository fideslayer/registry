use super::action_origin::ActorNames;

/// What an MCP client is called wherever a person sees it. A dynamically registered client picks its own
/// `client_name`, so that name is never stored or shown.
pub(crate) const THIRD_PARTY_MCP_CLIENT_LABEL: &str = "Third-party MCP client";

impl ActorNames {
    /// The client text that is stored: the fixed label whenever a client name came with the write.
    pub(crate) fn client_label(&self) -> Option<String> {
        self.client
            .as_ref()
            .map(|_| THIRD_PARTY_MCP_CLIENT_LABEL.to_string())
    }
}
