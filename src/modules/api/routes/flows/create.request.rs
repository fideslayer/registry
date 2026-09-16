use serde::Deserialize;

#[cfg(test)]
#[path = "create.request_tests.rs"]
mod tests;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Create flow request data used by the product API server.
pub(crate) struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `instructions` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. Before authoring `instructions`, list the authorized
    /// workspace's existing Flows. In an MCP client, call `registry__list_flows`; when a requested
    /// prerequisite (such as sign-in, email OTP, setup, or navigation) has an existing Flow, compose
    /// it with its exact `/flow-name` token rather than replacing it with generic prose. For example,
    /// start a Flow with `/login-email-otp` before its follow-on instructions. The reference is a
    /// Flow-composition token, not a URL. Do not include target URLs, hostnames, ports, deployment
    /// names, credentials, or execution location. The selected Registry-owned Environment supplies
    /// target-specific access instructions when a Run is created.
    pub(crate) instructions: String,
    /// Optional safe Mermaid flowchart source that documents this Flow.
    ///
    /// Prefer horizontal Mermaid flowcharts: `flowchart LR` (left to right) or
    /// `flowchart RL` (right to left), rather than TD/TB/BT, for readable Flow-page diagrams.
    #[schema(min_length = 1, max_length = 20480)]
    pub(crate) mermaid_flowchart: Option<String>,
    /// Active Report identifiers owned by the same System as this Flow.
    #[serde(default)]
    pub(crate) report_ids: Vec<String>,
}
