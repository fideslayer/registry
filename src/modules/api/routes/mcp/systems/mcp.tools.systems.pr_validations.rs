use axum::http::HeaderMap;
use serde_json::{json, Value};

use crate::modules::api::service::{
    systems_service::pr_validations::{
        controller::read_pr_validation,
        not_applicable::record_request,
        not_applicable_types::NotApplicableRequest,
        not_applicable_view::read_not_applicable,
    },
    AppState,
};

use super::super::mcp_arguments::{api_error, arg_str, opt_arg_str};
use super::super::mcp_errors::mcp_error;
use super::super::McpError;

/// Handles the PR validation and "not applicable" MCP tools. Returns `None` for other names.
pub(super) async fn call(
    state: &AppState,
    headers: &HeaderMap,
    name: &str,
    args: &Value,
) -> Option<Result<Value, McpError>> {
    Some(match name {
        "get_pr_validation" => get_validation(state, headers, args).await,
        "get_not_applicable" => get_not_applicable(state, headers, args).await,
        "record_not_applicable" => record(state, headers, args).await,
        _ => return None,
    })
}

/// Reads the gate verdict for one System and commit. Returns the HTTP status with the body.
async fn get_validation(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let sha = opt_arg_str(args, "sha");
    let (status, body) = read_pr_validation(state, headers, arg_str(args, "system_id")?, sha.as_deref())
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "status_code": status.as_u16(), "validation": body }))
}

/// Reads the recorded "not applicable" reason for one pull request commit.
async fn get_not_applicable(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let pr_number = pr_number(args)?;
    let view = read_not_applicable(state, headers, arg_str(args, "system_id")?, pr_number, arg_str(args, "sha")?)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "not_applicable": view }))
}

/// Records a "not applicable" decision. Owner rules and the workspace switch apply, as in REST.
async fn record(state: &AppState, headers: &HeaderMap, args: &Value) -> Result<Value, McpError> {
    let request: NotApplicableRequest = serde_json::from_value(args.clone())
        .map_err(|error| mcp_error(-32602, &error.to_string()))?;
    let record = record_request(state, headers, arg_str(args, "system_id")?, request)
        .await
        .map_err(|error| api_error(&error))?;
    Ok(json!({ "record": record }))
}

/// Reads the required pull request number argument.
fn pr_number(args: &Value) -> Result<u64, McpError> {
    args.get("pr_number")
        .and_then(Value::as_u64)
        .ok_or_else(|| mcp_error(-32602, "pr_number must be a positive integer"))
}
