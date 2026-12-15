use axum::http::HeaderMap;
use serde_json::{json, Value};

use crate::modules::api::service::{
    systems_route::CreateSystemRequest, systems_service, AppState,
};

use super::super::mcp_arguments::{api_error, arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::McpError;

/// Handles the System create and delete MCP tools. Returns `None` for other names.
pub(super) async fn call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    Some(match name {
        "create_system" => create(state, headers, args).await,
        "delete_system" => delete(state, headers, args).await,
        _ => return None,
    })
}

/// Creates a System in a workspace the caller belongs to, as REST does.
async fn create(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let request: CreateSystemRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let system = systems_service::create_system(state, headers, request)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "system": system }))
}

/// Soft-deletes one System. An unknown System is a not-found error, as in REST.
async fn delete(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let deleted = systems_service::delete_system(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    if !deleted {
        return Err(mcp_error(-32004, "system not found"));
    }
    Ok(json!({ "deleted": true }))
}
