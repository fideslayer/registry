use axum::http::HeaderMap;
use serde_json::{json, Value};

use crate::modules::api::service::{
    systems_service::system_github_repository::{self as links, LinkSystemGithubRepositoryRequest},
    AppState,
};

use super::super::mcp_arguments::{api_error, arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::McpError;

/// Handles the GitHub repository link tools. Returns `None` for other names.
pub(super) async fn call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    Some(match name {
        "get_system_github_repository" => get(state, headers, args).await,
        "link_system_github_repository" => link(state, headers, args).await,
        "unlink_system_github_repository" => unlink(state, headers, args).await,
        _ => return None,
    })
}

/// Reads the GitHub repository linked to one System.
async fn get(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let link = links::get_link(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "link": link }))
}

/// Replaces the GitHub repository linked to one System.
async fn link(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let request: LinkSystemGithubRepositoryRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let link = links::link(state, headers, arg_str(args, "system_id")?, request)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "link": link }))
}

/// Removes the GitHub repository link of one System.
async fn unlink(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    links::unlink(state, headers, arg_str(args, "system_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "unlinked": true }))
}
