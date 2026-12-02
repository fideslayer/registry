use serde_json::Value;

use super::{
    create_stored_run_for_flow, load_flow, required_flow_system_id, review_run_state,
    stop_run_state, AppState, CreateRunOptions, EnvironmentRef, GatewayPrincipal, McpError,
    ReviewDecision,
};
use super::mcp_arguments::{api_error, arg_str, opt_arg_str};
pub(crate) use super::mcp_errors::mcp_error;

/// Handles a previously authorized MCP tool call.
pub(crate) async fn mcp_tool_call(
    state: &std::sync::Arc<AppState>,
    name: &str,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let content = match name {
        "list_flows" | "get_flow" | "get_run_status" | "get_run_report" | "list_run_evidence" => {
            super::mcp_read_tool(state, name, args, principal)?
        }
        "create_run_for_flow" => create_run_for_flow_tool(state, args).await?,
        "record_review_decision" => review_tool(state, args)?,
        "submit_run_result" => super::mcp_submit_result::submit_result_tool(state, args, principal)?,
        "stop_run" => stop_tool(state, args)?,
        "retry_run" => retry_run_tool(state, args).await?,
        _ => return Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    };
    Ok(serde_json::json!({ "content": [{ "type": "json", "json": content }] }))
}

/// Creates one ready manual Run through MCP without launching an agent.
async fn create_run_for_flow_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let flow = state
        .with_db(|db| load_flow(db, flow_id))
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "flow not found"))?;
    let environment = opt_arg_str(args, "environment_key")
        .map(|key| {
            EnvironmentRef::parse(
                required_flow_system_id(&flow).map_err(|error| api_error(&error))?,
                key,
            )
            .map_err(|error: String| mcp_error(-32602, &error))
        })
        .transpose()?;
    let options = CreateRunOptions { environment, github: None };
    let stored = create_stored_run_for_flow(state, &flow, options)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": stored.run }))
}

/// Starts a retry run for the same flow through MCP.
async fn retry_run_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let flow_id = state
        .with_db(|db| super::load_run(db, run_id))
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?
        .run
        .flow_id;
    create_run_for_flow_tool(state, &serde_json::json!({ "flow_id": flow_id })).await
}

/// Records a product review decision through MCP.
fn review_tool(state: &std::sync::Arc<AppState>, args: &Value) -> Result<Value, McpError> {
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
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run.id);
    Ok(serde_json::json!({ "run": run }))
}

/// Stops one run through MCP.
fn stop_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    Ok(serde_json::json!({
        "run": stop_run_state(state, run_id).map_err(|error| api_error(&error))?
    }))
}
