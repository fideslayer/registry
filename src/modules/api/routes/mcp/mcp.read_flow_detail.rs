use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::mcp_read_authorization::require_access;
use super::mcp_read_tools::{api_error, arg_str};
use super::{load_flow, AppState, GatewayPrincipal, McpError};

/// Reads one flow after System membership authorization.
pub(super) fn get_flow_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let flow = state.with_db_mapped(
        |db| {
            let flow = load_flow(db, flow_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| super::mcp_error(-32004, "flow not found"))?;
            require_access(db, &flow, principal, SystemAction::ViewSystem)?;
            Ok(flow)
        },
        |error| api_error(&error),
    )?;
    Ok(serde_json::json!({ "flow": flow }))
}
