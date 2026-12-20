use super::*;

#[test]
fn passing_result_marks_run_done_with_standard_evidence() {
    let mut run = local_agent_run();
    let request = result_request(vec![
        step("open", StepStatus::Passed, vec!["shot-1"]),
        step("pay", StepStatus::Passed, vec![]),
    ]);

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(run.status, RunStatus::Done);
    assert_eq!(run.steps.as_ref().map(Vec::len), Some(2));
    assert_eq!(run.evidence_strength.as_deref(), Some("standard"));
    assert!(run.finished_at.is_some());
    assert_eq!(run.report.as_deref(), Some("checked"));
    assert_eq!(run.confidence, Some(0.9));
}

#[test]
fn failed_step_without_evidence_marks_run_failed_with_weaker_evidence() {
    let mut run = local_agent_run();
    let request = result_request(vec![step("pay", StepStatus::Failed, vec![])]);

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(run.status, RunStatus::Failed);
    assert_eq!(run.evidence_strength.as_deref(), Some("weaker"));
}

#[test]
fn passed_steps_without_evidence_store_none_strength() {
    let mut run = local_agent_run();
    let request = result_request(vec![
        step("open", StepStatus::Passed, vec![]),
        step("pay", StepStatus::Passed, vec![]),
    ]);

    apply_run_result(&mut run, request).expect("result applies");

    assert_eq!(run.evidence_strength.as_deref(), Some("none"));
}
