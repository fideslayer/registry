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
    /// A `/flow-name` string in `skill` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. Before authoring `skill`, list the authorized
    /// workspace's existing Flows. In an MCP client, call `registry__list_flows`; when a requested
    /// prerequisite (such as sign-in, email OTP, setup, or navigation) has an existing Flow, compose
    /// it with its exact `/flow-name` token rather than replacing it with generic prose. For example,
    /// start a Flow with `/login-email-otp` before its follow-on instructions. The reference is a
    /// Flow-composition token, not a URL. Do not include target URLs, hostnames, ports, deployment
    /// names, credentials, or execution location. The selected Registry-owned Environment supplies
    /// target-specific access instructions when a Run is created.
    #[serde(default, alias = "goal")]
    pub(crate) skill: String,
    /// Optional safe Mermaid flowchart source that documents this Flow.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schema(min_length = 1, max_length = 20480)]
    pub(crate) mermaid_flowchart: String,
    /// Stable identifiers for Reports resolved from explicit selection and `/report:<name>` directives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) report_ids: Vec<String>,
    /// Explicitly selected Report identifiers, separate from directive-derived references.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) manual_report_ids: Vec<String>,
    /// Immutable Report definitions captured when this Flow version was created.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) report_snapshots: Vec<crate::modules::api::service::ReportSnapshot>,
    /// Stable identity shared by every version of this logical Flow.
    #[serde(default)]
    pub(crate) root_id: String,
    /// Monotonically increasing version number for this immutable Flow revision.
    #[serde(default = "initial_version")]
    pub(crate) version: u32,
    /// Prior immutable Flow revision superseded by this version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) supersedes_id: Option<String>,
    /// Whether this is the active version shown in Flow discovery and lists.
    #[serde(default = "active_version")]
    pub(crate) is_active: bool,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

/// Supplies the initial Flow version number for legacy data.
const fn initial_version() -> u32 {
    1
}

/// Supplies the active state for legacy Flow records.
const fn active_version() -> bool {
    true
}
