use super::github_app_check_text::{
    approval_sentence, check_state, no_run_summary, verdict_label, AGENT_INSTRUCTION,
};
use crate::modules::api::service::systems_route::PrGateApproval;
use crate::modules::api::service::systems_service::pr_validations::Verdict;
use serde_json::{json, Value};

/// Check run name. It must equal the `FidesLayer` GitHub Action job name.
pub(crate) const CHECK_NAME: &str = "validation";

/// Title of the check and of the API verdict when the System turned enforcement off.
pub(crate) const ENFORCEMENT_OFF_TITLE: &str = "FidesLayer: enforcement off";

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
    /// Whether the agent's result or a person approves, from the System.
    pub(crate) approval: PrGateApproval,
    /// `FidesLayer` run page link, when `WEB_APP_URL` is set.
    pub(crate) run_url: Option<String>,
}

/// Builds the JSON body of `POST /repos/{owner}/{repo}/check-runs`.
pub(crate) fn check_run_body(check: &PendingCheck) -> Value {
    let (status, conclusion) = check_state(check.verdict);
    let label = verdict_label(check.verdict);
    let sentence = format!("FidesLayer run {} is {label}.", check.run_id);
    let who = approval_sentence(check.approval);
    let summary = check.run_url.as_ref().map_or_else(
        || format!("{sentence}\n{who}"),
        |url| format!("{sentence}\nView the FidesLayer run: {url}\n{who}"),
    );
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

/// Builds the `validation` success for a System with enforcement off. It records no Run.
pub(crate) fn enforcement_off_check_body(head_sha: &str) -> Value {
    json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "success",
        "output": {
            "title": ENFORCEMENT_OFF_TITLE,
            "summary": "FidesLayer enforcement is off for this System, so no run was needed. This pull request was not tested.",
        },
    })
}

/// Builds the `validation` failure that asks an agent for a run; `link` (web app home) is its `details_url`.
pub(crate) fn no_run_check_body(
    repository: &str,
    head_sha: &str,
    approval: PrGateApproval,
    link: Option<&str>,
) -> Value {
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "failure",
        "output": {
            "title": "FidesLayer: no run",
            "summary": no_run_summary(repository, head_sha, approval),
            "text": AGENT_INSTRUCTION,
        },
    });
    if let Some(url) = link {
        body["details_url"] = json!(url);
    }
    body
}

#[cfg(test)]
#[path = "routes.github_app_check_approval_tests.rs"]
mod approval_tests;
#[cfg(test)]
#[path = "routes.github_app_check_body_tests.rs"]
mod tests;
