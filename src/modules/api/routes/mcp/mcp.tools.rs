use serde_json::Value;

use super::{
    create_run_for_flow, load_flow, required_flow_system_id, review_run_state, stop_run_state,
    ApiError, AppState, CreateRunOptions, EnvironmentRef, GatewayPrincipal, McpError,
    ReviewDecision, RunTrigger,
};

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
        "start_run" => start_run_tool(state, args).await?,
        "record_review_decision" => review_tool(state, args)?,
        "stop_run" => stop_tool(state, args)?,
        "retry_run" => retry_run_tool(state, args).await?,
        _ => return Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    };
    Ok(serde_json::json!({ "content": [{ "type": "json", "json": content }] }))
}

/// Creates one ready manual Run through MCP without launching an agent.
async fn start_run_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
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
    let stored = create_run_for_flow(
        state,
        &flow,
        CreateRunOptions {
            trigger: RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment,
        },
    )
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
    start_run_tool(state, &serde_json::json!({ "flow_id": flow_id })).await
}

/// Records a product review decision through MCP.
fn review_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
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
    Ok(serde_json::json!({ "run": run }))
}

/// Stops one run through MCP.
fn stop_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    Ok(serde_json::json!({
        "run": stop_run_state(state, run_id).map_err(|error| api_error(&error))?
    }))
}

/// Extracts a required string argument from MCP tool args.
fn arg_str<'json>(args: &'json Value, key: &str) -> Result<&'json str, McpError> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| mcp_error(-32602, &format!("{key} is required")))
}

/// Extracts an optional string argument from MCP tool args.
fn opt_arg_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Converts API errors into MCP JSON-RPC errors.
fn api_error(error: &ApiError) -> McpError {
    mcp_error(-32099, &error.to_string())
}

/// Builds a JSON-RPC error response body.
pub(crate) fn mcp_error(code: i64, message: &str) -> McpError {
    McpError {
        code,
        message: message.to_string(),
    }
}
