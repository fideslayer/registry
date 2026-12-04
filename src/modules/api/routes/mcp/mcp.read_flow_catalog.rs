use serde_json::Value;

use super::mcp_read_tools::api_error;
use super::{load_flows, visible_flows, AppState, GatewayPrincipal, McpError};

/// Lists only the flows visible to a signed gateway principal.
pub(super) fn list_flows_tool(
    state: &AppState,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let flows = state.with_db_mapped(
        |db| {
            let flows = load_flows(db).map_err(|error| api_error(&error))?;
            match principal {
                Some(principal) => Ok(visible_flows(db, flows, principal)),
                None => Ok(flows),
            }
        },
        |error| api_error(&error),
    )?;
    Ok(serde_json::json!({ "flows": flows }))
}
