use axum::http::HeaderMap;
use serde_json::{Value, json};

use crate::modules::api::service::{
    AppState,
    system_members::{SystemMemberRole, service},
};

use super::super::McpError;
use super::super::mcp_arguments::{api_error, arg_str};
use super::super::mcp_errors::mcp_error;

/// Handles the System member MCP tools. Returns `None` for other names.
pub(super) async fn call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    Some(match name {
        "list_system_members" => list(state, headers, args).await,
        "upsert_system_member" => upsert(state, headers, args).await,
        "remove_system_member" => remove(state, headers, args).await,
        _ => return None,
    })
}

/// Lists members of one System. Needs manage-access rights, as REST does.
async fn list(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let members = service::list_system_members(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "members": members }))
}

/// Creates or updates one member of one System.
async fn upsert(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let role: SystemMemberRole =
        serde_json::from_value(args.get("role").cloned().unwrap_or(Value::Null))
            .map_err(|_error| mcp_error(-32602, "role must be owner, manager, or viewer"))?;
    let member = service::upsert_system_member(
        state,
        headers,
        arg_str(args, "system_id")?.to_string(),
        arg_str(args, "user_id")?.to_string(),
        role,
    )
    .await
    .map_err(|error| api_error(&error))?;
    Ok(json!({ "member": member }))
}

/// Removes one member and returns the remaining members.
async fn remove(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let members = service::remove_system_member(
        state,
        headers,
        arg_str(args, "system_id")?,
        arg_str(args, "user_id")?,
    )
    .await
    .map_err(|error| api_error(&error))?;
    Ok(json!({ "members": members }))
}
