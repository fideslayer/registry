use axum::{http::HeaderMap, Json};
use serde_json::Value;
use std::sync::Arc;

use super::mcp_context::{verify_gateway_context, GatewayPrincipal};
use super::{
    mcp_error, mcp_tool_call, mcp_tool_is_mutating, mcp_tools, AppState, McpError, McpRequest,
    McpResponse,
};

/// Handles JSON-RPC requests for the centralized product MCP endpoint.
#[utoipa::path(
    post,
    path = "/mcp",
    request_body = Object,
    responses((status = 200, description = "MCP JSON-RPC response", body = Object))
)]
pub(crate) async fn mcp(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpRequest>,
) -> Json<McpResponse> {
    let id = request.id.clone();
    let result = handle_mcp(&state, &headers, request).await;
    Json(match result {
        Ok(result) => McpResponse {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        },
        Err(error) => McpResponse {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(error),
        },
    })
}

/// Routes supported MCP JSON-RPC methods.
async fn handle_mcp(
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
    let principal = authorize_tool(state, headers, name)?;
    let args = params.get("arguments").unwrap_or(&Value::Null);
    mcp_tool_call(state, name, args, principal.as_ref()).await
}

/// Authorizes MCP tool access based on mutability and API key state.
fn authorize_tool(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
) -> Result<Option<GatewayPrincipal>, McpError> {
    let Some(mutating) = mcp_tool_is_mutating(&state.settings, name) else {
        return Err(mcp_error(-32601, "unknown or disabled MCP tool"));
    };
    if !state.settings.mcp_require_auth && !mutating {
        return Ok(None);
    }
    if state.settings.mcp_require_auth && !mutating {
        let secret = state
            .settings
            .mcp_gateway_context_secret
            .as_deref()
            .ok_or_else(|| mcp_error(-32001, "MCP gateway context is not configured"))?;
        return verify_gateway_context(headers, secret, chrono::Utc::now().timestamp()).map(Some);
    }
    let expected = state
        .settings
        .mcp_api_key
        .as_deref()
        .ok_or_else(|| mcp_error(-32001, "MCP API key is not configured"))?;
    let provided = headers
        .get("x-mcp-api-key")
        .and_then(|value| value.to_str().ok());
    if provided == Some(expected) {
        Ok(None)
    } else {
        Err(mcp_error(-32000, "MCP authorization failed"))
    }
}
