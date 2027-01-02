use serde_json::Value;

use super::{mcp_error, AppState, GatewayPrincipal, McpError};
use super::super::mcp_arguments::{api_error, arg_str};
use crate::modules::api::service::ApiError;

/// Starts a retry run for the same flow and GitHub context through MCP.
pub(super) async fn retry_run_tool(
    state: &std::sync::Arc<AppState>,
    args: &Value,
    principal: Option<&GatewayPrincipal>,
) -> Result<Value, McpError> {
    let run_id = arg_str(args, "run_id")?;
    let flow_id = state
        .with_db(|db| super::super::load_run(db, run_id))
        .map_err(|error| api_error(&error))?
        .ok_or_else(|| mcp_error(-32004, "run not found"))?
        .run
        .flow_id;
    let github = state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT github_repository_id, github_repository, github_pr_number, github_head_sha, github_pr_title FROM runs WHERE id = $1",
                &[&run_id],
            ).map_err(ApiError::read)?;
            Ok((row.get::<_, Option<String>>(0), row.get::<_, Option<String>>(1), row.get::<_, Option<i64>>(2), row.get::<_, Option<String>>(3), row.get::<_, Option<String>>(4)))
        })
        .map_err(|error| api_error(&error))?;
    let mut retry_args = serde_json::json!({ "flow_id": flow_id });
    let (repository_id, repository, pr_number, head_sha, pr_title) = github;
    match (repository_id, repository, pr_number, head_sha) {
        (None, None, None, None) => {}
        (Some(repository_id), Some(repository), Some(pr_number), Some(head_sha)) => {
            retry_args["github"] = serde_json::json!({
                "repository_id": repository_id,
                "repository": repository,
                "pr_number": pr_number,
                "head_sha": head_sha,
                "pr_title": pr_title,
            });
        }
        // A Run stores all four columns together. A partial set is data damage, so the retry
        // stops instead of starting a run without the GitHub context.
        _ => {
            return Err(mcp_error(
                -32099,
                "the GitHub context stored on the run is incomplete; the retry was not started",
            ));
        }
    }
    super::create_run_for_flow_tool(state, &retry_args, principal).await
}
