use crate::modules::api::service::systems_service::pr_validations::Verdict;
use serde_json::{json, Value};

/// Check run name. It must equal the `FidesLayer` GitHub Action job name.
pub(crate) const CHECK_NAME: &str = "validation";

/// A check run that the verdict of one Run decides.
pub(crate) struct PendingCheck {
    /// GitHub full repository name in `owner/name` form, taken from the System link.
    pub(crate) repository: String,
    /// GitHub numeric repository identifier of the linked repository.
    pub(crate) repository_id: u64,
    /// Pull request head commit.
    pub(crate) head_sha: String,
    /// Run that produced the verdict, sent as the external id.
    pub(crate) run_id: String,
    /// Gate verdict to publish.
    pub(crate) verdict: Verdict,
    /// `FidesLayer` run page link, when `WEB_APP_URL` is set.
    pub(crate) run_url: Option<String>,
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
const fn verdict_label(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Pending => "pending",
        Verdict::Approved => "approved",
        Verdict::Failed => "failed",
        Verdict::Rejected => "rejected",
    }
}

/// Builds the JSON body of `POST /repos/{owner}/{repo}/check-runs`.
pub(crate) fn check_run_body(check: &PendingCheck) -> Value {
    let (status, conclusion) = check_state(check.verdict);
    let label = verdict_label(check.verdict);
    let sentence = format!("FidesLayer run {} is {label}.", check.run_id);
    let summary = match &check.run_url {
        Some(url) => format!("{sentence}\nView the FidesLayer run: {url}"),
        None => sentence,
    };
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": check.head_sha,
        "status": status,
        "external_id": check.run_id,
        "output": {
            "title": format!("FidesLayer: {label}"),
            "summary": summary,
        },
    });
    if let Some(conclusion) = conclusion {
        body["conclusion"] = json!(conclusion);
    }
    if let Some(url) = &check.run_url {
        body["details_url"] = json!(url);
    }
    body
}

/// Builds the `validation` failure that asks an agent for a run; `link` (start-a-run page) is its `details_url`.
pub(crate) fn no_run_check_body(repository: &str, head_sha: &str, link: Option<&str>) -> Value {
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "failure",
        "output": {
            "title": "FidesLayer: no run",
            "summary": format!(
                "No FidesLayer run for {repository}@{head_sha}. Agent: pick the matching flows with list_flows and get_flow on the FidesLayer MCP server, create a run with create_run_for_flow (flow_id plus github {{repository_id, repository, pr_number, head_sha}}), run it, and submit it with submit_run_result. The check updates by itself."
            ),
        },
    });
    if let Some(url) = link {
        body["details_url"] = json!(url);
    }
    body
}

#[cfg(test)]
#[path = "routes.github_app_check_body_tests.rs"]
mod tests;
