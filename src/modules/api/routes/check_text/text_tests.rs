use super::*;

#[test]
fn no_run_summary_tells_people_no_run_checked_the_commit() {
    assert_eq!(
        no_run_summary("owner/name", "abc", PrGateApproval::AgentResult),
        "No FidesLayer run checked this commit yet (owner/name@abc). An AI agent must run the matching FidesLayer flows on this pull request.\nThis System lets the agent's own run approve this pull request; no person needs to approve."
    );
}

#[test]
fn approval_sentence_names_who_approves() {
    assert_eq!(
        approval_sentence(PrGateApproval::AgentResult),
        "This System lets the agent's own run approve this pull request; no person needs to approve."
    );
    assert_eq!(
        approval_sentence(PrGateApproval::HumanReview),
        "This System needs a person to approve the run; the agent's own result is not enough."
    );
}
