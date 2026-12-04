use serde_json::{json, Value};

use crate::modules::api::service::systems_service::pr_validations::Verdict;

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
    let mut body = json!({
        "name": CHECK_NAME,
        "head_sha": check.head_sha,
        "status": status,
        "external_id": check.run_id,
        "output": {
            "title": format!("FidesLayer: {label}"),
            "summary": format!("FidesLayer run {} is {label}.", check.run_id),
        },
    });
    if let Some(conclusion) = conclusion {
        body["conclusion"] = json!(conclusion);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts_map_to_check_status_and_conclusion() {
        assert_eq!(check_state(Verdict::Pending), ("in_progress", None));
        assert_eq!(
            check_state(Verdict::Approved),
            ("completed", Some("success"))
        );
        assert_eq!(check_state(Verdict::Failed), ("completed", Some("failure")));
    }

    #[test]
    fn check_run_body_names_the_action_job_and_commit() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let check = PendingCheck {
            repository: "owner/name".to_string(),
            repository_id: 1,
            head_sha: sha.to_string(),
            run_id: "run-1".to_string(),
            verdict: Verdict::Rejected,
        };
        let body = check_run_body(&check);
        assert_eq!(body["name"], "validation");
        assert_eq!(body["head_sha"], sha);
        assert_eq!(body["conclusion"], "failure");
        assert_eq!(body["external_id"], "run-1");
    }
}
