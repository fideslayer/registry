use axum::http::HeaderMap;
use serde_json::Value;
use tracing::{field::Empty, Span};

use crate::modules::api::service::AppState;

use super::McpError;

#[path = "mcp.tools.systems.read_update.rs"]
/// Handles the System read and update MCP tools.
mod read_update;
use read_update::{get_system, list_systems, update_system};

#[path = "mcp.tools.systems.github_repository.rs"]
/// Handles the GitHub repository link MCP tools.
mod github_repository;

#[path = "mcp.tools.systems.pr_validations.rs"]
/// Handles the PR validation and not-applicable MCP tools.
mod pr_validation_tools;

#[path = "mcp.tools.systems.lifecycle.rs"]
/// Handles the System create and delete MCP tools.
mod lifecycle;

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
    if let Some(content) = members::call(state, headers, name, args).await {
        return Some(content);
    }
    if let Some(content) = lifecycle::call(state, headers, name, args).await {
        return Some(content);
    }
    pr_validation_tools::call(state, headers, name, args).await
}
