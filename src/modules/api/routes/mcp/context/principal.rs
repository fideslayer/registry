#[derive(Debug, Clone, Eq, PartialEq)]
/// Gateway identity trusted only after HMAC context verification.
pub(crate) struct GatewayPrincipal {
    /// Stable user identifier from the gateway.
    pub(crate) user_id: String,
    /// Workspace boundary from the gateway.
    pub(crate) workspace_id: String,
    /// How the request arrived: `ui`, `mcp`, `api`, or `unknown` for v1.
    pub(crate) channel: &'static str,
    /// Credential kind: `session`, `mcp_oauth`, `api_token`, or `unknown` for v1.
    pub(crate) credential_type: &'static str,
    /// OAuth client id or API token id, or `-` for a browser session.
    pub(crate) client: String,
    /// Derived actor. Always `unverified` until the passkey step-up slice.
    pub(crate) actor: &'static str,
    /// Signed-in person's display name from the v2 context, cleaned. Null when absent.
    pub(crate) subject_name: Option<String>,
    /// Fixed label `Third-party MCP client` for a third-party MCP client that sent a name. The name it
    /// chose is never kept. Null otherwise.
    pub(crate) client_name: Option<String>,
}
