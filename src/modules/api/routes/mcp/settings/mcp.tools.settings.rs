use axum::http::HeaderMap;
use serde_json::{json, Value};
use tracing::{field::Empty, Span};

use crate::modules::api::service::{
    settings_route, settings_service, settings_types::EnvironmentSettings, AppState,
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
        "get_not_applicable_setting" => get_switch(state, headers, args).await,
        "put_not_applicable_setting" => put_switch(state, headers, args).await,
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

/// Reads the workspace "not applicable" validation switch. Membership applies, as in REST.
async fn get_switch(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let allow = settings_route::validation_toggle::read_switch(state, headers, arg_str(args, "workspace_id")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "setting": { "allow_not_applicable_validation": allow } }))
}

/// Saves the workspace "not applicable" validation switch. Only an owner may change it, as in REST.
async fn put_switch(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let allow = args
        .get("allow_not_applicable_validation")
        .and_then(Value::as_bool)
        .ok_or_else(|| mcp_error(-32602, "allow_not_applicable_validation must be true or false"))?;
    let saved = settings_route::validation_toggle::write_switch(state, headers, arg_str(args, "workspace_id")?, allow)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "setting": { "allow_not_applicable_validation": saved } }))
}
