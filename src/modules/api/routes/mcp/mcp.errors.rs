use super::McpError;

/// Builds a JSON-RPC error response body.
pub(crate) fn mcp_error(code: i64, message: &str) -> McpError {
    McpError {
        code,
        message: message.to_string(),
    }
}