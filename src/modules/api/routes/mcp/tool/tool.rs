use serde::Serialize;
use serde_json::Value;

/// MCP tool descriptor for product-facing agents.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct McpTool {
    /// Stable MCP tool name.
    pub(crate) name: &'static str,
    /// Human-readable tool description.
    pub(crate) description: &'static str,
    /// JSON Schema for the tool arguments.
    #[serde(rename = "inputSchema")]
    pub(crate) input_schema: Value,
    /// Whether the tool changes product state.
    #[serde(skip_serializing)]
    pub(crate) mutating: bool,
}
