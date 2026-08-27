/// Extracts an optional string argument from MCP tool args.
fn opt_arg_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Converts API errors into MCP JSON-RPC errors.
fn api_error(error: &ApiError) -> McpError {
    mcp_error(-32099, &error.to_string())
}

/// Builds a JSON-RPC error response body.
pub(crate) fn mcp_error(code: i64, message: &str) -> McpError {
    McpError {
        code,
        message: message.to_string(),
    }
}
