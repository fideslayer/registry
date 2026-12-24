use super::github_app_check_text::{approval_sentence, check_state, verdict_label};
use crate::modules::api::service::systems_route::PrGateApproval;
use crate::modules::api::service::systems_service::pr_validations::Verdict;
use serde_json::{json, Value};

#[path = "body_no_run.rs"]
/// Builds the check bodies for a System with no Run or enforcement off.
mod no_run;
pub(crate) use no_run::{enforcement_off_check_body, no_run_check_body};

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
    /// `planning` or `running` while the Run has no result.
    pub(crate) progress: Option<&'static str>,
}

/// Builds the JSON body of `POST /repos/{owner}/{repo}/check-runs`.
pub(crate) fn check_run_body(check: &PendingCheck) -> Value {
    let (status, conclusion) = check_state(check.verdict);
    let label = verdict_label(check.verdict);
    let word = check.progress.filter(|_| status == "in_progress").unwrap_or(label);
    let sentence = format!("FidesLayer run {} is {word}.", check.run_id);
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
            "title": format!("FidesLayer: {word}"),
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

#[cfg(test)]
#[path = "approval_tests.rs"]
mod approval_tests;
#[cfg(test)]
#[path = "body_tests.rs"]
mod tests;
