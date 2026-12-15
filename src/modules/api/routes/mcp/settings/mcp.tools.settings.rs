use axum::http::HeaderMap;
use serde_json::{json, Value};
use tracing::{field::Empty, Span};

use crate::modules::api::service::{
    settings_service, settings_types::EnvironmentSettings, AppState,
};

use super::mcp_arguments::{api_error, arg_str};
use super::mcp_errors::mcp_error;
use super::McpError;

/// Handles the workspace settings MCP tools. Returns `None` for other names.
#[tracing::instrument(
    skip_all,
    fields(tool = %name, otel.status_code = Empty, otel.status_description = Empty)
)]
pub(crate) async fn settings_tool_call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    let content = match name {
        "get_environment_settings" => get_environments(state, headers, args).await,
        "update_environment_settings" => update_environments(state, headers, args).await,
        _ => return None,
    };
    if let Err(error) = &content {
        let span = Span::current();
        span.record("otel.status_code", "ERROR");
        span.record("otel.status_description", error.message.as_str());
        tracing::error!(tool = name, code = error.code, "settings MCP tool failed");
    }
    Some(content.map(|json| json!({ "content": [{ "type": "json", "json": json }] })))
}

/// Reads the environment settings of one workspace the caller can view.
async fn get_environments(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let settings = settings_service::visible_environment_settings(state, headers, arg_str(args, "workspace_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "settings": settings }))
}

/// Replaces the environment settings of one workspace. Owner rules apply, as in REST.
async fn update_environments(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    if !args.get("environments").is_some_and(Value::is_array) {
        return Err(mcp_error(-32602, "environments is required and must be an array"));
    }
    let settings: EnvironmentSettings = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let saved = settings_service::replace_environment_settings(
        state,
        headers,
        arg_str(args, "workspace_id")?,
        settings,
    )
    .await
    .map_err(|error| api_error(&error))?;
    Ok(json!({ "settings": saved }))
}
