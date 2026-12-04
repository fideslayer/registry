use crate::modules::api::service::mermaid_flowchart::MermaidFlowchart;
use serde::Deserialize;
use serde_json::Value;

use super::McpFlowSelection;

/// Creates a Flow after validating a prior discovery capability.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowCreateRequest {
    /// Signed capability returned by discovery.
    pub(crate) capability_token: String,
    /// System that owns the new Flow.
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    /// Catalog kind bound to the capability.
    pub(crate) catalog: String,
    /// Existing Flows selected by the agent for composition.
    pub(crate) selected_flows: Vec<McpFlowSelection>,
    /// Optional explicit name for the new Flow.
    pub(crate) name: Option<String>,
    /// New Flow instructions and ordered slash references.
    pub(crate) instructions: String,
    #[cfg_attr(
        not(test),
        expect(
            clippy::missing_docs_in_private_items,
            reason = "The shared type owns the schema description; field docs override it."
        )
    )]
    pub(crate) mermaid_flowchart: Option<MermaidFlowchart>,
    #[serde(default)]
    /// Reports attached to the new Flow.
    pub(crate) report_ids: Vec<String>,
    #[serde(flatten)]
    /// Forward-compatible fields reserved for future precondition policies.
    pub(crate) _future: std::collections::HashMap<String, Value>,
}

/// Supplies the default Flow catalog name.
fn default_catalog() -> String {
    "flows".to_string()
}

#[cfg(test)]
#[path = "mcp.precondition.request_tests.rs"]
mod tests;
