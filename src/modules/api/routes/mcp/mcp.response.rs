use serde::Serialize;
use serde_json::Value;

/// MCP JSON-RPC response returned by the centralized product MCP endpoint.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct McpResponse {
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

/// MCP JSON-RPC error payload.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct McpError {
    /// JSON-RPC error code.
    pub(crate) code: i64,
    /// Safe error message.
    pub(crate) message: String,
}
