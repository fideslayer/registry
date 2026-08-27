use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::{
    artifact_manifest, load_flow, load_flows, load_run, mcp_error, require_flow_access,
    visible_flows, ApiError, AppState, Flow, GatewayPrincipal, McpError,
};

/// Handles an existing read-only MCP tool call.
pub(crate) fn mcp_read_tool(
    state: &AppState,
    name: &str,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    match name {
        "list_flows" => list_flows_tool(state, principal),
        "get_flow" => get_flow_tool(state, args, principal),
        "get_run_status" => get_run_tool(state, args, principal, SystemAction::ViewSystem),
        "get_run_report" => get_run_report_tool(state, args, principal),
        "list_run_evidence" => list_run_evidence_tool(state, args, principal),
        _ => Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    }
}

/// Lists only the flows visible to a signed gateway principal.
fn list_flows_tool(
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

/// Reads one flow after System membership authorization.
fn get_flow_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let flow = state.with_db_mapped(
        |db| {
            let flow = load_flow(db, flow_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| mcp_error(-32004, "flow not found"))?;
            require_access(db, &flow, principal, SystemAction::ViewSystem)?;
            Ok(flow)
        },
        |error| api_error(&error),
    )?;
    Ok(serde_json::json!({ "flow": flow }))
}

/// Reads a run and checks its owning flow's System membership.
fn get_run_tool(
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
                .ok_or_else(|| mcp_error(-32004, "run not found"))?;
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
