use serde_json::Value;

use super::mcp_arguments::{api_error, arg_str};
use super::{mcp_error, submit_run_result_state};
use super::{AppState, McpError, SubmitRunResultRequest};

/// Records the one-time local-agent result of a Run through MCP.
pub(super) fn submit_result_tool(state: &AppState, args: &Value) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let request: SubmitRunResultRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let run = submit_run_result_state(state, run_id, request).map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": run }))
}
