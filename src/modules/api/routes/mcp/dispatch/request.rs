use serde::Deserialize;
use serde_json::Value;

/// MCP JSON-RPC request accepted by the centralized product MCP endpoint.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct McpRequest {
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
