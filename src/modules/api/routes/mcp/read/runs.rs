use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::mcp_read_authorization::{flow_for_run, require_access};
use super::mcp_read_tools::{api_error, arg_str};
use super::{load_run, AppState, GatewayPrincipal, McpError};

/// Reads a run and checks its owning flow's System membership.
pub(super) fn get_run_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
    action: SystemAction,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let stored = state.with_db_mapped(
        |db| {
            let stored = load_run(db, run_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| super::mcp_error(-32004, "run not found"))?;
            let flow = flow_for_run(db, &stored.run.flow_id)?;
            require_access(db, &flow, principal, action)?;
            Ok(stored)
        },
        |error| api_error(&error),
    )?;
    if action == SystemAction::ViewReport {
        return Ok(serde_json::json!({
            "run_id": stored.run.id,
            "report": stored.run.report,
            "report_answers": stored.run.report_answers
        }));
    }
    Ok(serde_json::json!({ "run": stored.run }))
}

/// Reads a report after requiring the stronger report action.
pub(super) fn get_run_report_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    get_run_tool(state, args, principal, SystemAction::ViewReport)
}
