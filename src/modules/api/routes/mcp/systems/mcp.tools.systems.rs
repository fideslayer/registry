use axum::http::HeaderMap;
use serde_json::Value;
use tracing::{Span, field::Empty};

use crate::modules::api::service::{AppState, systems_route::UpdateSystemRequest, systems_service};

use super::McpError;
use super::mcp_arguments::{api_error, arg_str, opt_arg_str};
use super::mcp_errors::mcp_error;

#[path = "mcp.tools.systems.github_repository.rs"]
/// Handles the GitHub repository link MCP tools.
mod github_repository;

#[path = "mcp.tools.systems.members.rs"]
/// Handles the System member MCP tools.
mod members;

/// Handles the System MCP tools with the caller's signed gateway headers.
///
/// Returns `None` for any other tool name so the caller falls through.
#[tracing::instrument(
    skip_all,
    fields(tool = %name, otel.status_code = Empty, otel.status_description = Empty)
)]
pub(crate) async fn systems_tool_call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    let content = match name {
        "list_systems" => list_systems(state, headers, args).await,
        "get_system" => get_system(state, headers, args).await,
        "update_system" => update_system(state, headers, args).await,
        _ => family_call(state, headers, name, args).await?,
    };
    if let Err(error) = &content {
        let span = Span::current();
        span.record("otel.status_code", "ERROR");
        span.record("otel.status_description", error.message.as_str());
        tracing::error!(tool = name, code = error.code, "System MCP tool failed");
    }
    Some(content.map(|json| serde_json::json!({ "content": [{ "type": "json", "json": json }] })))
}

/// Routes a tool name to the System family that owns it.
async fn family_call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    if let Some(content) = github_repository::call(state, headers, name, args).await {
        return Some(content);
    }
    members::call(state, headers, name, args).await
}

/// Lists Systems the caller can view, optionally scoped to one workspace.
async fn list_systems(
    state: &AppState,
    headers: &HeaderMap,
    args: &Value,
) -> Result<Value, McpError> {
    let workspace_id = opt_arg_str(args, "workspace_id");
    let systems = systems_service::list_visible_systems(state, headers, workspace_id.as_deref())
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "systems": systems }))
}

/// Reads one System the caller can view.
async fn get_system(
    state: &AppState,
    headers: &HeaderMap,
    args: &Value,
) -> Result<Value, McpError> {
    let system = systems_service::get_system(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "system": system }))
}

/// Updates one System name and PR gate settings. The REST rules apply unchanged.
async fn update_system(
    state: &AppState,
    headers: &HeaderMap,
    args: &Value,
) -> Result<Value, McpError> {
    let request: UpdateSystemRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let system =
        systems_service::update_system(state, headers, arg_str(args, "system_id")?, request)
            .await
            .map_err(|error| api_error(&error))?;
    Ok(serde_json::json!({ "system": system }))
}
