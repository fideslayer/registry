use axum::http::HeaderMap;
use serde_json::Value;

use crate::modules::api::service::{systems_route::UpdateSystemRequest, systems_service, AppState};

use super::super::mcp_arguments::{api_error, arg_str, opt_arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::McpError;

/// Lists Systems the caller can view, optionally scoped to one workspace.
pub(super) async fn list_systems(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let workspace_id = opt_arg_str(args, "workspace_id");
    let systems = systems_service::list_visible_systems(state, headers, workspace_id.as_deref())
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "systems": systems }))
}

/// Reads one System the caller can view.
pub(super) async fn get_system(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let system = systems_service::get_system(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "system": system }))
}

/// Updates one System name and PR gate settings. The REST rules apply unchanged.
pub(super) async fn update_system(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let request: UpdateSystemRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let system = systems_service::update_system(state, headers, arg_str(args, "system_id")?, request)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "system": system }))
}
