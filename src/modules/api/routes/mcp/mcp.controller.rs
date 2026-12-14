use axum::{http::HeaderMap, Json};
use std::sync::Arc;

use super::mcp_context::{verify_gateway_context, GatewayPrincipal};
use super::{
    mcp_error, mcp_tool_is_mutating, AppState, McpError, McpRequest, McpResponse,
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
    let result = super::mcp_request_dispatch::handle_mcp(&state, &headers, request).await;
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

/// Authorizes MCP tool access based on mutability and API key state.
pub(crate) fn authorize_tool(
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
        return verified_principal(state, headers).map(Some);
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
        if matches!(name, "submit_run_result" | "update_system") && state.settings.mcp_require_auth {
            return verified_principal(state, headers).map(Some);
        }
        Ok(None)
    } else {
        Err(mcp_error(-32000, "MCP authorization failed"))
    }
}

/// Verifies the signed gateway context; a missing or invalid one is refused.
fn verified_principal(state: &AppState, headers: &HeaderMap) -> Result<GatewayPrincipal, McpError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| mcp_error(-32001, "MCP gateway context is not configured"))?;
    verify_gateway_context(headers, secret, crate::modules::api::clock::now_unix())
}
