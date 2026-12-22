use serde_json::Value;

use super::{ApiError, McpError, mcp_error};

/// Extracts a required string argument from MCP tool arguments.
pub(crate) fn arg_str<'json>(args: &'json Value, key: &str) -> Result<&'json str, McpError> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| mcp_error(-32602, &format!("{key} is required")))
}

/// Extracts an optional string argument from MCP tool arguments.
pub(crate) fn opt_arg_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Converts API errors into MCP JSON-RPC errors.
pub(crate) fn api_error(error: &ApiError) -> McpError {
    mcp_error(-32099, &error.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_server_fault_keeps_its_detail() {
        let error = super::ApiError::Configuration("cause-marker".to_string());
        assert!(super::api_error(&error).message.contains("cause-marker"));
    }
}
