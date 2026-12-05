/// Agent instruction for the no-run check, shown in `output.text`.
pub(crate) const AGENT_INSTRUCTION: &str = "Agent: pick the matching flows with list_flows and get_flow on the FidesLayer MCP server, create a run with create_run_for_flow (flow_id plus github {repository_id, repository, pr_number, head_sha}), run it, and submit it with submit_run_result. The check updates by itself.";

/// Plain summary for people when no run checked the commit.
pub(crate) fn no_run_summary(repository: &str, head_sha: &str) -> String {
    format!("No FidesLayer run checked this commit yet ({repository}@{head_sha}). An AI agent must run the matching FidesLayer flows on this pull request.")
}

#[cfg(test)]
#[path = "routes.github_app_check_text_tests.rs"]
mod tests;
