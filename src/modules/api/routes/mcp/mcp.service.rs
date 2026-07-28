use super::{ApiError, McpTool, Settings};

/// Read-only MCP tools enabled by default.
const READONLY_TOOLS: &[McpTool] = &[
    McpTool {
        name: "list_flows",
        description: "List configured QA flows.",
        mutating: false,
    },
    McpTool {
        name: "get_flow",
        description: "Read one configured QA flow by flow_id.",
        mutating: false,
    },
    McpTool {
        name: "get_run_status",
        description: "Read one run status by run_id.",
        mutating: false,
    },
    McpTool {
        name: "get_run_report",
        description: "Read one run Report by run_id.",
        mutating: false,
    },
    McpTool {
        name: "list_run_evidence",
        description: "List one run Evidence Bundle artifacts by run_id.",
        mutating: false,
    },
];

/// Mutating MCP tools enabled only with explicit auth configuration.
const MUTATING_TOOLS: &[McpTool] = &[
    McpTool {
        name: "start_run",
        description: "Start a flow run by flow_id.",
        mutating: true,
    },
    McpTool {
        name: "record_review_decision",
        description: "Record a pass, block, or exception review decision for a run.",
        mutating: true,
    },
    McpTool {
        name: "stop_run",
        description: "Stop a running run by run_id.",
        mutating: true,
    },
    McpTool {
        name: "retry_run",
        description: "Start a retry run for the same flow as an existing run.",
        mutating: true,
    },
];

/// Validates centralized MCP configuration before the API starts.
pub(crate) fn validate_mcp_settings(settings: &Settings) -> Result<(), ApiError> {
    if settings.mcp_mutating_tools_enabled && settings.mcp_api_key.is_none() {
        return Err(ApiError::Configuration(
            "MCP_API_KEY is required when MCP mutating tools are enabled".to_string(),
        ));
    }
    if settings.mcp_require_auth && settings.mcp_api_key.is_none() {
        return Err(ApiError::Configuration(
            "MCP_API_KEY is required when MCP auth is required".to_string(),
        ));
    }
    Ok(())
}

/// Returns the enabled centralized MCP tool descriptors.
pub(crate) fn mcp_tools(settings: &Settings) -> Vec<McpTool> {
    let mut tools = Vec::new();
    if settings.mcp_readonly_tools_enabled {
        tools.extend_from_slice(READONLY_TOOLS);
    }
    if settings.mcp_mutating_tools_enabled {
        tools.extend_from_slice(MUTATING_TOOLS);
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
