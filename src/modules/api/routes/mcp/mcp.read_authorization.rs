use super::flows_route_service::access_policy::SystemAction;
use super::mcp_read_tools::api_error;
use super::{load_flow, mcp_error, require_flow_access, Flow, GatewayPrincipal, McpError};

/// Resolves a run's owning flow without revealing a broken mapping.
pub(super) fn flow_for_run(
    db: &mut postgres::Client,
    flow_id: &str,
) -> Result<Flow, McpError> {
    load_flow(db, flow_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(forbidden)
}

/// Enforces a verified gateway principal only when MCP auth is enabled.
pub(super) fn require_access(
    db: &mut postgres::Client,
    flow: &Flow,
    principal: Option<&GatewayPrincipal>,
    action: SystemAction,
) -> Result<(), McpError> {
    principal.map_or(Ok(()), |principal| {
        require_flow_access(db, flow, principal, action)
    })
}

/// Returns a generic authorization failure for missing resource mappings.
fn forbidden() -> McpError {
    mcp_error(-32000, "MCP authorization failed")
}
