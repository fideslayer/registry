use serde_json::json;

use super::{ApiError, McpTool, Settings};

/// Read-only MCP tools enabled by default.
const READONLY_TOOLS: &[(&str, &str, bool)] = &[
    ("list_flows", "List configured QA flows.", false),
    ("get_flow", "Read one configured QA flow by flow_id.", false),
    ("get_run_status", "Read one run status by run_id.", false),
    ("get_run_report", "Read one run Report by run_id.", false),
    (
        "list_run_evidence",
        "List one run Evidence Bundle artifacts by run_id.",
        false,
    ),
];

/// Mutating MCP tools enabled only with explicit auth configuration.
const MUTATING_TOOLS: &[(&str, &str, bool)] = &[
    (
        "create_run_for_flow",
        "Create a Run for a Flow by flow_id.",
        true,
    ),
    (
        "record_review_decision",
        "Record a pass, block, or exception review decision for a run.",
        true,
    ),
    ("stop_run", "Stop a running run by run_id.", true),
    (
        "retry_run",
        "Start a retry run for the same flow as an existing run.",
        true,
    ),
];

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
            READONLY_TOOLS
                .iter()
                .map(|(name, description, mutating)| mcp_tool(name, description, *mutating)),
        );
    }
    if settings.mcp_mutating_tools_enabled {
        tools.extend(
            MUTATING_TOOLS
                .iter()
                .map(|(name, description, mutating)| mcp_tool(name, description, *mutating)),
        );
    }
    tools
}

/// Builds one MCP tool descriptor with the arguments used by its dispatcher.
fn mcp_tool(name: &'static str, description: &'static str, mutating: bool) -> McpTool {
    McpTool {
        name,
        description,
        input_schema: input_schema(name),
        mutating,
    }
}
