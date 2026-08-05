use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
/// MCP JSON-RPC request accepted by the centralized product MCP endpoint.
pub struct McpRequest {
    /// JSON-RPC protocol version.
    pub(crate) jsonrpc: Option<String>,
    /// Caller-provided request id.
    pub(crate) id: Option<Value>,
    /// MCP method name.
    pub(crate) method: String,
    /// MCP method parameters.
    #[serde(default)]
    pub(crate) params: Value,
}

#[derive(Debug, Clone, Serialize)]
/// MCP JSON-RPC response returned by the centralized product MCP endpoint.
pub struct McpResponse {
    /// JSON-RPC protocol version.
    pub(crate) jsonrpc: &'static str,
    /// Caller-provided request id.
    pub(crate) id: Option<Value>,
    /// Successful method result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) result: Option<Value>,
    /// Error method result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<McpError>,
}

#[derive(Debug, Clone, Serialize)]
/// MCP JSON-RPC error payload.
pub struct McpError {
    /// JSON-RPC error code.
    pub(crate) code: i64,
    /// Safe error message.
    pub(crate) message: String,
}

#[derive(Debug, Clone, Serialize)]
/// MCP tool descriptor for product-facing agents.
pub struct McpTool {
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
