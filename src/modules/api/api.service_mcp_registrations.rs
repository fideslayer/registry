use super::{
    ApiError, AppState, CreateFlowRequest, CreateRunOptions, EnvironmentRef, Flow,
    GatewayPrincipal, McpError, McpRequest, McpResponse, McpTool, ReviewDecision, Settings,
    artifact_manifest, create_stored_run_for_flow, flows_create_service, flows_route_service,
    load_flow, load_flows, load_run, mcp_error, mcp_read_tool, mcp_tool_call,
    mcp_tool_is_mutating, mcp_tools, normalized_system_id, require_flow_access,
    required_flow_system_id, review_run_state, stop_run_state, submit_run_result_state, visible_flows,
    SubmitRunResultRequest,
};

#[path = "routes/mcp/mcp.authorization.rs"]
/// Provides internal `mcp_authorization` behavior.
pub(crate) mod mcp_authorization;
#[path = "routes/mcp/mcp.arguments.rs"]
/// Decodes and maps MCP tool arguments.
pub(crate) mod mcp_arguments;
#[path = "routes/mcp/mcp.github_context.rs"]
/// Parses the optional GitHub context of an MCP run request.
pub(crate) mod mcp_github_context;
#[path = "routes/mcp/mcp.context.rs"]
/// Provides internal `mcp_context` behavior.
pub(crate) mod mcp_context;
#[path = "routes/mcp/mcp.errors.rs"]
/// Builds MCP JSON-RPC error responses.
mod mcp_errors;
#[path = "routes/mcp/mcp.precondition.rs"]
/// Provides stateless MCP read-before-mutation flow capabilities.
pub(crate) mod mcp_precondition;
#[path = "routes/mcp/mcp.request_dispatch.rs"]
/// Routes MCP JSON-RPC methods and tool calls.
pub(crate) mod mcp_request_dispatch;
#[path = "routes/mcp/flow_catalog_hash.rs"]
/// Provides Flow catalog hashing for stateless MCP capabilities.
pub(crate) mod mcp_precondition_hash;
#[path = "routes/mcp/mcp.read_tools.rs"]
/// Provides internal `mcp_read_tools` behavior.
pub(crate) mod mcp_read_tools;
#[path = "routes/mcp/mcp.read_authorization.rs"]
/// Provides System-membership checks for MCP resource reads.
pub(crate) mod mcp_read_authorization;
#[path = "routes/mcp/mcp.read_evidence.rs"]
/// Provides MCP evidence-read projections.
pub(crate) mod mcp_read_evidence;
#[path = "routes/mcp/mcp.read_flow_catalog.rs"]
/// Provides MCP Flow catalog reads.
pub(crate) mod mcp_read_flow_catalog;
#[path = "routes/mcp/mcp.read_flow_detail.rs"]
/// Provides MCP Flow detail reads.
pub(crate) mod mcp_read_flow_detail;
#[path = "routes/mcp/mcp.read_runs.rs"]
/// Provides MCP Run and report reads.
pub(crate) mod mcp_read_runs;
#[path = "routes/mcp/mcp.controller.rs"]
/// Provides internal `mcp_route` behavior.
pub(crate) mod mcp_route;
#[path = "routes/mcp/mcp.service.rs"]
/// Provides internal `mcp_service` behavior.
pub(crate) mod mcp_service;
#[path = "routes/mcp/mcp.tool_catalog.rs"]
/// Defines MCP tool availability by authorization category.
pub(crate) mod mcp_tool_catalog;
#[path = "routes/mcp/mcp.tool_contracts.rs"]
/// Defines MCP tool descriptors and request JSON Schemas.
mod mcp_tool_contracts;
#[path = "routes/mcp/settings/mcp.tools.settings.rs"]
/// Handles the workspace settings MCP tools.
pub(crate) mod mcp_tools_settings;
#[path = "routes/mcp/systems/mcp.tools.systems.rs"]
/// Handles the System MCP tools.
pub(crate) mod mcp_tools_systems;
#[path = "routes/mcp/mcp.tools.submit_result.rs"]
/// Handles the `submit_run_result` MCP tool.
pub(crate) mod mcp_submit_result;
#[path = "routes/mcp/mcp.tools.rs"]
/// Provides internal `mcp_tools_impl` behavior.
pub(crate) mod mcp_tools_impl;
#[path = "routes/mcp/mcp.types.rs"]
/// Provides internal `mcp_types` behavior.
pub(crate) mod mcp_types;
