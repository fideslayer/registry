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

#[test]
fn agent_instruction_lists_steps_in_order() {
    let at = |step: &str| AGENT_INSTRUCTION.find(step);
    assert!(at("1. ").is_some());
    assert!(at("1. ") < at("2. "));
    assert!(at("2. ") < at("3. "));
    assert!(at("3. ") < at("4. "));
}

#[test]
fn agent_instruction_tells_agent_to_relist_and_link_flows() {
    assert!(AGENT_INSTRUCTION.contains("call `list_flows` again"));
    assert!(AGENT_INSTRUCTION.contains("Start each `/flow:<flow name>` link on its own line."));
    assert!(AGENT_INSTRUCTION.contains("Linked Flows must be in `selected_flows`"));
    assert!(!AGENT_INSTRUCTION.contains("<flow-name>"));
}
