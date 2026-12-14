use axum::http::HeaderMap;
use serde_json::Value;
use std::sync::Arc;

use super::{
    mcp_error, mcp_tool_call, mcp_tools, AppState, McpError, McpRequest,
};

/// Routes supported MCP JSON-RPC methods.
pub(super) async fn handle_mcp(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    request: McpRequest,
) -> Result<Value, McpError> {
    if request.jsonrpc.as_deref() != Some("2.0") {
        return Err(mcp_error(-32600, "jsonrpc must be 2.0"));
    }
    match request.method.as_str() {
        "initialize" => Ok(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": {
                "name": "fideslayer-mcp",
                "title": "FidesLayer MCP",
                "version": env!("CARGO_PKG_VERSION")
            },
            "instructions": "Use FidesLayer MCP to inspect and operate Flows, Runs, Reports, and Evidence.",
            "capabilities": { "tools": {} }
        })),
        "tools/list" => Ok(serde_json::json!({ "tools": mcp_tools(&state.settings) })),
        "tools/call" => call_tool(state, headers, &request.params).await,
        _ => Err(mcp_error(-32601, "unsupported MCP method")),
    }
}

/// Dispatches an MCP tools/call request.
async fn call_tool(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    params: &Value,
) -> Result<Value, McpError> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| mcp_error(-32602, "tool name is required"))?;
    let principal = super::mcp_route::authorize_tool(state, headers, name)?;
    let args = params.get("arguments").unwrap_or(&Value::Null);
    let result = if let Some(result) = super::mcp_tools_systems::systems_tool_call(state, headers, name, args).await {
        result
    } else if let Some(result) = super::mcp_tools_settings::settings_tool_call(state, headers, name, args).await {
        result
    } else {
        mcp_tool_call(state, name, args, principal.as_ref()).await
    };
    // Tools that change a verdict publish the check run after a successful change.
    let verdict_tool = matches!(name, "record_review_decision" | "submit_run_result" | "stop_run");
    if let (Ok(_), true, Some(run_id)) =
        (&result, verdict_tool, args.get("run_id").and_then(Value::as_str))
    {
        crate::modules::api::service::github_app_checks::publish_pr_check(state, run_id);
    }
    result
}
