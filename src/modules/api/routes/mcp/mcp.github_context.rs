use serde_json::Value;

use super::{McpError, mcp_arguments::api_error, mcp_errors::mcp_error};
use crate::modules::api::service::RunGithubContext;

/// Parses the optional `github` object with the REST request type and validates it.
pub(crate) fn github_context_arg(args: &Value) -> Result<Option<RunGithubContext>, McpError> {
    let Some(value) = args.get("github").filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let context: RunGithubContext = serde_json::from_value(value.clone())
        .map_err(|error| mcp_error(-32602, &format!("invalid github: {error}")))?;
    context.validate().map_err(|error| api_error(&error))?;
    Ok(Some(context))
}
