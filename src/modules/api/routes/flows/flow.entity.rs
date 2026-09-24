use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "flow.entity_tests.rs"]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Flow data used by the product API server.
pub(crate) struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Owning System id. Product authorization is scoped to this shared System resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: String,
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
    // Responses always serialize `instructions`, even when legacy input defaulted it.
    // Keep that server guarantee explicit in the generated client contract.
    #[serde(default, alias = "goal")]
    #[schema(required = true)]
    pub(crate) instructions: String,
    /// Optional safe Mermaid flowchart source that documents this Flow.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schema(min_length = 1, max_length = 20480)]
    pub(crate) mermaid_flowchart: String,
    /// Stable identifiers for active System-owned Reports evaluated during each Run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) report_ids: Vec<String>,
    /// User-assigned labels for finding and grouping reusable Flows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schema(max_items = 20, min_items = 0)]
    pub(crate) tags: Vec<String>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}
