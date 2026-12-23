use serde_json::Value;

use super::flows_route_service::access_policy::SystemAction;
use super::mcp_read_authorization::{flow_for_run, require_access};
use super::mcp_read_tools::{api_error, arg_str};
use super::{artifact_manifest, load_run, AppState, GatewayPrincipal, McpError};

/// Lists evidence only after requiring access to the owning System.
pub(super) fn list_run_evidence_tool(
    state: &AppState,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let stored = state.with_db_mapped(
        |db| {
            let stored = load_run(db, run_id)
                .map_err(|error| api_error(&error))?
                .ok_or_else(|| super::mcp_error(-32004, "run not found"))?;
            let flow = flow_for_run(db, &stored.run.flow_id)?;
            require_access(db, &flow, principal, SystemAction::ViewSystem)?;
            Ok(stored)
        },
        |error| api_error(&error),
    )?;
    Ok(serde_json::json!({
        "run_id": run_id,
        "artifact_manifest": artifact_manifest(&stored, &[], None)
    }))
}
