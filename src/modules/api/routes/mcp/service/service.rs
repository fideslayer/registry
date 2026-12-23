use super::{
    mcp_tool_catalog::{MUTATING_TOOLS, READONLY_TOOLS}, mcp_tool_contracts::mcp_tool_contract,
    ApiError, McpTool, Settings,
};

/// Validates centralized MCP configuration before the API starts.
pub(crate) fn validate_mcp_settings(settings: &Settings) -> Result<(), ApiError> {
    if settings.mcp_mutating_tools_enabled && settings.mcp_api_key.is_none() {
        return Err(ApiError::Configuration(
            "MCP_API_KEY is required when MCP mutating tools are enabled".to_string(),
        ));
    }
    if settings.mcp_require_auth && settings.mcp_gateway_context_secret.is_none() {
        return Err(ApiError::Configuration(
            "MCP_GATEWAY_CONTEXT_SECRET is required when MCP auth is required".to_string(),
        ));
    }
    Ok(())
}

/// Returns the enabled `FidesLayer` MCP tool descriptors.
pub(crate) fn mcp_tools(settings: &Settings) -> Vec<McpTool> {
    let mut tools = Vec::new();
    if settings.mcp_readonly_tools_enabled {
        tools.extend(
            READONLY_TOOLS.iter().map(|(name, description, mutating)| {
                mcp_tool_contract(name, description, *mutating)
            }),
        );
    }
    if settings.mcp_mutating_tools_enabled {
        tools.extend(
            MUTATING_TOOLS.iter().map(|(name, description, mutating)| {
                mcp_tool_contract(name, description, *mutating)
            }),
        );
    }
    tools
}

/// Returns enabled centralized MCP tool names.
#[cfg(test)]
pub(crate) fn mcp_tool_names(settings: &Settings) -> Vec<&'static str> {
    mcp_tools(settings)
        .into_iter()
        .map(|tool| tool.name)
        .collect()
}

/// Returns whether an enabled MCP tool mutates product state.
pub(crate) fn mcp_tool_is_mutating(settings: &Settings, tool_name: &str) -> Option<bool> {
    mcp_tools(settings)
        .into_iter()
        .find(|tool| tool.name == tool_name)
        .map(|tool| tool.mutating)
}
