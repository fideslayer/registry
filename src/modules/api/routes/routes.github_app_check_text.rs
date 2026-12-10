use crate::modules::api::service::{
    github_app_check_body::CHECK_NAME, systems_route::PrGateApproval,
    systems_service::pr_validations::Verdict,
};
use serde_json::{json, Value};

/// Agent instruction for the no-run check, shown in `output.text`.
pub(crate) const AGENT_INSTRUCTION: &str = "Agent: pick the matching flows with list_flows and get_flow on the FidesLayer MCP server, create a run with create_run_for_flow (flow_id plus github {repository_id, repository, pr_number, head_sha}), run it, and submit it with submit_run_result. The check updates by itself.";

/// Plain summary for people when no run checked the commit.
pub(crate) fn no_run_summary(repository: &str, head_sha: &str, approval: PrGateApproval) -> String {
    format!("No FidesLayer run checked this commit yet ({repository}@{head_sha}). An AI agent must run the matching FidesLayer flows on this pull request.\n{}", approval_sentence(approval))
}

/// Says who approves the pull request under the System.
pub(crate) const fn approval_sentence(approval: PrGateApproval) -> &'static str {
    match approval {
        PrGateApproval::AgentResult => "This System lets the agent's own run approve this pull request; no person needs to approve.",
        PrGateApproval::HumanReview => "This System needs a person to approve the run; the agent's own result is not enough.",
    }
}

/// Maps a verdict to the check-run `status` and `conclusion`.
pub(crate) const fn check_state(verdict: Verdict) -> (&'static str, Option<&'static str>) {
    match verdict {
        Verdict::Pending => ("in_progress", None),
        Verdict::Approved => ("completed", Some("success")),
        Verdict::Failed | Verdict::Rejected => ("completed", Some("failure")),
    }
}

/// Names a verdict for the check-run output.
pub(crate) const fn verdict_label(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Pending => "pending",
        Verdict::Approved => "approved",
        Verdict::Failed => "failed",
        Verdict::Rejected => "rejected",
    }
}

/// Green check for a recorded "not applicable" decision; the summary names the reason.
pub(crate) fn green_not_applicable_body(head_sha: &str, reason: &str, link: Option<&str>) -> Value {
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "success",
        "output": {
            "title": "FidesLayer: not applicable",
            "summary": format!("No FidesLayer flow applies: {reason}"),
        },
    });
    if let Some(url) = link {
        body["details_url"] = json!(url);
    }
    body
}

#[cfg(test)]
#[path = "routes.github_app_check_text_tests.rs"]
mod tests;
