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
