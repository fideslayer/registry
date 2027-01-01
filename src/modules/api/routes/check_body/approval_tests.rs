use super::*;
use crate::modules::api::service::systems_service::pr_validations::Verdict;

const AGENT: &str =
    "This System lets the agent's own run approve this pull request; no person needs to approve.";
const HUMAN: &str =
    "This System needs a person to approve the run; the agent's own result is not enough.";

fn found(run_url: Option<&str>, approval: PrGateApproval) -> PendingCheck {
    PendingCheck {
        repository: "owner/name".to_string(),
        repository_id: 1,
        head_sha: "abc".to_string(),
        run_id: "run-1".to_string(),
        verdict: Verdict::Rejected,
        approval,
        run_url: run_url.map(str::to_string),
        progress: None,
    }
}

#[test]
fn found_summary_ends_with_the_approval_sentence() {
    let url = "https://app.example.com/runs/run-1";
    let agent = check_run_body(&found(None, PrGateApproval::AgentResult));
    assert_eq!(
        agent["output"]["summary"],
        format!("FidesLayer run run-1 is rejected.\n{AGENT}")
    );
    let human = check_run_body(&found(Some(url), PrGateApproval::HumanReview));
    assert_eq!(
        human["output"]["summary"],
        format!("FidesLayer run run-1 is rejected.\nView the FidesLayer run: {url}\n{HUMAN}")
    );
}

#[test]
fn no_run_summary_without_a_link_ends_with_the_approval_sentence() {
    for (approval, sentence) in [
        (PrGateApproval::AgentResult, AGENT),
        (PrGateApproval::HumanReview, HUMAN),
    ] {
        let body = no_run_check_body("owner/name", "abc", approval, None);
        assert!(body["output"]["summary"]
            .as_str()
            .unwrap()
            .ends_with(&format!("\n{sentence}")));
    }
}

#[test]
fn title_names_the_progress_only_while_the_check_runs() {
    let mut check = found(None, PrGateApproval::HumanReview);
    check.progress = Some("planning");
    check.verdict = Verdict::Pending;
    assert_eq!(check_run_body(&check)["output"]["title"], "FidesLayer: planning");
    check.verdict = Verdict::Failed;
    assert_eq!(check_run_body(&check)["output"]["title"], "FidesLayer: failed");
}
