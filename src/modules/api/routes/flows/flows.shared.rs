use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Owning System id. Product authorization is scoped to this shared System resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: String,
    /// Legacy fallback site URL for clients that have not moved to workspace environments.
    #[serde(alias = "target_url")]
    #[serde(default)]
    pub(crate) site_url: String,
    #[serde(default)]
    #[schema(value_type = Object)]
    /// Legacy flow-owned environment prompts retained for backward compatibility.
    pub(crate) environments: BTreeMap<String, FlowEnvironment>,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    #[serde(default)]
    #[schema(value_type = Object)]
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    #[serde(default)]
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    #[serde(default)]
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
/// Named environment startup instruction for a flow.
pub struct FlowEnvironment {
    /// Stable persisted System identifier used for authorization and relations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Product system this environment belongs to, for example a managed website.
    ///
    /// This is a backward-compatible display projection, not an authorization key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_name: Option<String>,
    /// First-class target URL for this System Environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) site_url: Option<String>,
    /// Initial prompt prepended when running this environment.
    pub(crate) initial_prompt: String,
    /// Runtime field accepted for internal adapter selection; not exposed as a user choice.
    #[serde(default)]
    pub(crate) runtime: EnvironmentRuntime,
    /// Attribute-based access policy for this System boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) access_policy: Option<SystemAccessPolicy>,
}

#[path = "flows.access.rs"]
pub(crate) mod access_policy;
pub(crate) use access_policy::SystemAccessPolicy;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Runtime target enum retained for manager compatibility.
pub enum EnvironmentRuntime {
    #[default]
    /// Run as a Kubernetes Job/Pod through the runtime manager adapter.
    Kubernetes,
    /// Legacy local Docker-backed runtime manager path, not selectable by users.
    Docker,
    /// ECS/Fargate-backed production runtime manager path.
    Ecs,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Update flow request data used by the product API server.
pub struct UpdateFlowRequest {
    /// Human-readable Flow name.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Goal the Flow validates.
    #[schema(min_length = 1)]
    pub(crate) goal: String,
}

#[derive(Debug, Deserialize)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Legacy fallback site URL for clients that have not moved to workspace environments.
    #[serde(default)]
    pub(crate) site_url: String,
    #[serde(default)]
    /// Legacy flow-owned environment prompts retained for backward compatibility.
    pub(crate) environments: BTreeMap<String, FlowEnvironment>,
    /// Goal value for this API data type.
    pub(crate) goal: String,
    /// Auth hint value for this API data type.
    pub(crate) auth_hint: Option<String>,
    /// Success hint value for this API data type.
    pub(crate) success_hint: Option<String>,
    /// Report template JSON that tells the agent which answers to return.
    pub(crate) report_template: Option<Value>,
    /// Requested number of child agents for the flow.
    pub(crate) agent_count: Option<u8>,
    /// Optional advanced child-agent roles.
    pub(crate) agent_roles: Option<Vec<String>>,
}
