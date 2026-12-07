use serde_json::Value;

use super::{
    create_stored_run_for_flow, load_flow, required_flow_system_id, AppState, CreateRunOptions,
    EnvironmentRef, GatewayPrincipal, McpError,
};
use super::super::mcp_arguments::{api_error, arg_str, opt_arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::mcp_github_context::github_context_arg;
use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;

/// Creates one ready manual Run through MCP without launching an agent.
pub(super) async fn create_run_for_flow_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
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
    let options = CreateRunOptions { environment, github: github_context_arg(args)? };
    let stored = create_stored_run_for_flow(state, &flow, options)
        .await
        .map_err(|error| api_error(&error))?;
    let (origin, subject) = WriteOrigin::for_principal(principal);
    record_origin(state, RecordType::Run, &stored.run.id, &subject, &origin, &stored.run.created_at)
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": stored.run, "origin": origin }))
}
