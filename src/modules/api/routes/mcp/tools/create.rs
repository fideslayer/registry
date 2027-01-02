use serde_json::Value;

use super::{
    create_stored_run_for_flow, load_flow, required_flow_system_id, AppState, CreateRunOptions,
    EnvironmentRef, GatewayPrincipal, McpError,
};
use super::super::mcp_arguments::{api_error, arg_str, opt_arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::mcp_github_context::github_context_arg;
use super::super::flows_route_service::access_policy::SystemAction;
use super::super::mcp_read_authorization::require_access;
use crate::modules::api::service::systems_service::system_github_repository::load_link_for_repository;
use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;

/// Creates one ready manual Run through MCP without launching an agent.
pub(super) async fn create_run_for_flow_tool(
    state: &std::sync::Arc<AppState>,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let flow_id = arg_str(args, "flow_id")?;
    let flow = state
        .with_db(|db| load_flow(db, flow_id))
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "flow not found"))?;
    state.with_db_mapped(
        |db| require_access(db, &flow, principal, SystemAction::TriggerRun),
        |error| api_error(&error),
    )?;
    let github = github_context_arg(args)?;
    if let Some(context) = &github {
        let system_id = required_flow_system_id(&flow).map_err(|error| api_error(&error))?;
        let linked = load_link_for_repository(state, system_id, &context.repository_id)
            .map_err(|error| api_error(&error))?
            .ok_or_else(|| mcp_error(-32602, "github repository is not linked to the flow System"))?;
        // GitHub names are case-insensitive, so the name is compared the same way.
        if !linked.repository.eq_ignore_ascii_case(&context.repository) {
            return Err(mcp_error(
                -32602,
                "github.repository does not match the repository linked to the flow System",
            ));
        }
    }
    let environment = opt_arg_str(args, "environment_key")
        .map(|key| {
            EnvironmentRef::parse(
                required_flow_system_id(&flow).map_err(|error| api_error(&error))?,
                key,
            )
            .map_err(|error: String| mcp_error(-32602, &error))
        })
        .transpose()?;
    let options = CreateRunOptions { environment, github };
    let stored = create_stored_run_for_flow(state, &flow, options)
        .await
        .map_err(|error| api_error(&error))?;
    let (origin, subject) = WriteOrigin::for_principal(principal);
    record_origin(state, RecordType::Run, &stored.run.id, &subject, &origin, &stored.run.created_at)
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "run": stored.run, "origin": origin }))
}
