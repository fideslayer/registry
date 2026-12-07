/// Creates Runs through MCP.
#[path = "mcp.tools.create.rs"]
mod create;
use create::create_run_for_flow_tool;

/// Retries a Run through MCP.
#[path = "mcp.tools.retry.rs"]
mod retry;
use retry::retry_run_tool;

use serde_json::Value;

use super::{
    create_stored_run_for_flow, load_flow, required_flow_system_id, review_run_state,
    stop_run_state, AppState, CreateRunOptions, EnvironmentRef, GatewayPrincipal, McpError,
    ReviewDecision,
};
use super::mcp_arguments::{api_error, arg_str, opt_arg_str};
pub(crate) use super::mcp_errors::mcp_error;
use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;

/// Handles a previously authorized MCP tool call.
pub(crate) async fn mcp_tool_call(
    state: &AppState,
    name: &str,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let content = match name {
        "list_flows" | "get_flow" | "get_run_status" | "get_run_report" | "list_run_evidence" => {
            super::mcp_read_tool(state, name, args, principal)?
        }
        "create_run_for_flow" => create_run_for_flow_tool(state, args, principal).await?,
        "record_review_decision" => review_tool(state, args, principal)?,
        "submit_run_result" => super::mcp_submit_result::submit_result_tool(state, args, principal)?,
        "stop_run" => stop_tool(state, args)?,
        "retry_run" => retry_run_tool(state, args, principal).await?,
        _ => return Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    };
    Ok(serde_json::json!({ "content": [{ "type": "json", "json": content }] }))
}

/// Records a product review decision through MCP.
fn review_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let decision = match arg_str(args, "decision")? {
        "pass" => ReviewDecision::Pass,
        "block" => ReviewDecision::Block,
        "exception" => ReviewDecision::Exception,
        _ => {
            return Err(mcp_error(
                -32602,
                "decision must be pass, block, or exception",
            ))
        }
    };
    let run = review_run_state(state, run_id, decision, opt_arg_str(args, "note"))
        .map_err(|error| api_error(&error))?;
    let (origin, subject) = WriteOrigin::for_principal(principal);
    let reviewed_at = run.reviewed_at.as_deref().unwrap_or_default();
    record_origin(state, RecordType::RunReview, run_id, &subject, &origin, reviewed_at)
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": run, "origin": origin }))
}

/// Stops one run through MCP.
fn stop_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    Ok(serde_json::json!({
        "run": stop_run_state(state, run_id).map_err(|error| api_error(&error))?
    }))
}
