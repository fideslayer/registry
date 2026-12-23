use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::mcp_arguments::{api_error, arg_str};
use super::mcp_read_authorization::{flow_for_run, require_access};
use super::{load_run, mcp_error, submit_run_result_state};
use super::{AppState, GatewayPrincipal, McpError, SubmitRunResultRequest};

/// Records the one-time local-agent result of a Run through MCP.
/// With a verified principal (`mcp_require_auth`), only the owning workspace may submit;
/// without one (auth off) the check is skipped, as in the read tools.
pub(super) fn submit_result_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let request: SubmitRunResultRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    state.with_db_mapped(
        |db| {
            let stored = load_run(db, run_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| mcp_error(-32004, "run not found"))?;
            let flow = flow_for_run(db, &stored.run.flow_id)?;
            require_access(db, &flow, principal, SystemAction::TriggerRun)
        },
        |error| api_error(&error),
    )?;
    let run = submit_run_result_state(state, run_id, request).map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": run }))
}
