use serde_json::Value;

use super::{
    artifact_manifest, create_run_for_flow, load_flow, load_flows, load_run, review_run_state,
    stop_run_state, ApiError, AppState, CreateRunOptions, McpError, ReviewDecision, RunTrigger,
};

/// Handles a previously authorized MCP tool call.
pub(crate) async fn mcp_tool_call(
    state: &AppState,
    name: &str,
    args: &Value,
) -> Result<Value, McpError> {
    let content = match name {
        "list_flows" => list_flows_tool(state)?,
        "get_flow" => get_flow_tool(state, args)?,
        "get_run_status" => get_run_status_tool(state, args)?,
        "get_run_report" => get_run_report_tool(state, args)?,
        "list_run_evidence" => list_run_evidence_tool(state, args)?,
        "start_run" => start_run_tool(state, args).await?,
        "record_review_decision" => review_tool(state, args)?,
        "stop_run" => stop_tool(state, args)?,
        "retry_run" => retry_run_tool(state, args).await?,
        _ => return Err(mcp_error(-32601, "unknown or disabled MCP tool")),
    };
    Ok(serde_json::json!({ "content": [{ "type": "json", "json": content }] }))
}

/// Lists configured flows through MCP.
fn list_flows_tool(state: &AppState) -> Result<Value, McpError> {
    let db = state.lock_db().map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "flows": load_flows(&db).map_err(|error| api_error(&error))? }))
}

/// Reads one configured flow through MCP.
fn get_flow_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let db = state.lock_db().map_err(|error| api_error(&error))?;
    let flow = load_flow(&db, flow_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "flow not found"))?;
    drop(db);
    Ok(serde_json::json!({ "flow": flow }))
}

/// Reads one run status through MCP.
fn get_run_status_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let db = state.lock_db().map_err(|error| api_error(&error))?;
    let stored = load_run(&db, run_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?;
    drop(db);
    Ok(serde_json::json!({ "run": stored.run }))
}

/// Reads one run report through MCP.
fn get_run_report_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let db = state.lock_db().map_err(|error| api_error(&error))?;
    let stored = load_run(&db, run_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?;
    drop(db);
    Ok(serde_json::json!({
        "run_id": stored.run.id,
        "report": stored.run.report,
        "report_answers": stored.run.report_answers
    }))
}

/// Lists artifact manifest refs for one run through MCP.
fn list_run_evidence_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let db = state.lock_db().map_err(|error| api_error(&error))?;
    let stored = load_run(&db, run_id)
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?;
    drop(db);
    Ok(serde_json::json!({
        "run_id": run_id,
        "artifact_manifest": artifact_manifest(&stored, &[], None)
    }))
}

/// Starts one manual run through MCP.
async fn start_run_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let flow = {
        let db = state.lock_db().map_err(|error| api_error(&error))?;
        load_flow(&db, flow_id)
            .map_err(|error| api_error(&error))?
            .ok_or_else(|| mcp_error(-32004, "flow not found"))?
    };
    let stored = create_run_for_flow(
        state,
        &flow,
        CreateRunOptions {
            trigger: RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment_key: opt_arg_str(args, "environment_key"),
        },
    )
    .await
    .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": stored.run }))
}

/// Starts a retry run for the same flow through MCP.
async fn retry_run_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let flow_id = {
        let db = state.lock_db().map_err(|error| api_error(&error))?;
        load_run(&db, run_id)
            .map_err(|error| api_error(&error))?
            .ok_or_else(|| mcp_error(-32004, "run not found"))?
            .run
            .flow_id
    };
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
    Ok(
        serde_json::json!({ "run": stop_run_state(state, run_id).map_err(|error| api_error(&error))? }),
    )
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
