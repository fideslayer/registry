use serde_json::Value;

use super::{mcp_error, AppState, GatewayPrincipal, McpError};
use super::super::mcp_arguments::{api_error, arg_str};

/// Starts a retry run for the same flow through MCP.
pub(super) async fn retry_run_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let flow_id = state
        .with_db(|db| super::super::load_run(db, run_id))
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?
        .run
        .flow_id;
    super::create_run_for_flow_tool(state, &serde_json::json!({ "flow_id": flow_id }), principal).await
}
