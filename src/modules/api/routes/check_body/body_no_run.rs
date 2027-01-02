use serde_json::{json, Value};

use super::super::github_app_check_text::{no_run_summary, AGENT_INSTRUCTION};
use super::{CHECK_NAME, ENFORCEMENT_OFF_TITLE};
use crate::modules::api::service::systems_route::PrGateApproval;

/// Builds the `validation` success for a System with enforcement off. It records no Run.
/// `link` (the enforcement-off page) is its `details_url`.
pub(crate) fn enforcement_off_check_body(head_sha: &str, link: Option<&str>) -> Value {
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "success",
        "output": {
            "title": ENFORCEMENT_OFF_TITLE,
            "summary": "FidesLayer enforcement is off for this System, so no run was needed. This pull request was not tested.",
        },
    });
    if let Some(url) = link {
        body["details_url"] = json!(url);
    }
    body
}

/// Builds the `validation` failure that asks an agent for a run. `link` (the no-run page) is its
/// `details_url` and is also added to the summary as a line.
pub(crate) fn no_run_check_body(
    repository: &str,
    head_sha: &str,
    approval: PrGateApproval,
    link: Option<&str>,
) -> Value {
    let mut summary = no_run_summary(repository, head_sha, approval);
    if let Some(url) = link {
        summary = format!("{summary}\nOpen the NO RUN page: {url}");
    }
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "failure",
        "output": {
            "title": "FidesLayer: no run",
            "summary": summary,
            "text": AGENT_INSTRUCTION,
        },
    });
    if let Some(url) = link {
        body["details_url"] = json!(url);
    }
    body
}
