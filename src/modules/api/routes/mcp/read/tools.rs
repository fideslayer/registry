use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::{mcp_error, ApiError, AppState, GatewayPrincipal, McpError};
use super::{
    mcp_read_evidence::list_run_evidence_tool, mcp_read_flow_catalog::list_flows_tool,
    mcp_read_flow_detail::get_flow_tool,
    mcp_read_runs::{get_run_report_tool, get_run_tool},
};

/// Handles an existing read-only MCP tool call.
pub(crate) fn mcp_read_tool(
    state: &AppState,
    name: &str,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    match name {
        "list_flows" => list_flows_tool(state, principal),
        "get_flow" => get_flow_tool(state, args, principal),
        "get_run_status" => get_run_tool(state, args, principal, SystemAction::ViewSystem),
        "get_run_report" => get_run_report_tool(state, args, principal),
        "list_run_evidence" => list_run_evidence_tool(state, args, principal),
        _ => Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    }
}

/// Extracts a required string argument from MCP arguments.
pub(super) fn arg_str<'json>(args: &'json Value, key: &str) -> Result<&'json str, McpError> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| mcp_error(-32602, &format!("{key} is required")))
}

/// Converts storage failures into MCP responses.
pub(super) fn api_error(error: &ApiError) -> McpError {
    super::mcp_error(-32099, &error.client_message())
}
