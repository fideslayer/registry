use super::*;

fn local_agent_run() -> Run {
    Run {
        execution_target: Some(RunExecutionTarget::LocalAgent),
        status: RunStatus::Ready,
        ..run_for_test()
    }
}

fn step(key: &str, status: StepStatus, evidence: Vec<&str>) -> RunStepResult {
    RunStepResult {
        key: key.to_string(),
        status,
        duration_ms: Some(10),
        note: None,
        evidence: evidence.into_iter().map(str::to_string).collect(),
    }
}

fn result_request(steps: Vec<RunStepResult>) -> SubmitRunResultRequest {
    SubmitRunResultRequest {
        steps,
        report: Some("checked".to_string()),
        report_answers: None,
        confidence: Some(0.9),
    }
}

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
fn non_local_agent_run_rejects_result() {
    for target in [Some(RunExecutionTarget::Remote), None] {
        let mut run = Run {
            execution_target: target,
            ..local_agent_run()
        };
        let result = apply_run_result(&mut run, result_request(Vec::new()));

        assert!(matches!(result, Err(ApiError::BadRequest(_))));
        assert!(run.steps.is_none());
    }
}

#[test]
fn second_result_on_same_run_conflicts() {
    let mut run = local_agent_run();
    apply_run_result(&mut run, result_request(Vec::new())).expect("first result applies");

    let result = apply_run_result(&mut run, result_request(Vec::new()));

    assert!(matches!(result, Err(ApiError::Conflict(_))));
}
