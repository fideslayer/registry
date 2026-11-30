use super::*;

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
    let one = || result_request(vec![step("open", StepStatus::Passed, vec![])]);
    apply_run_result(&mut run, one()).expect("first result applies");

    let result = apply_run_result(&mut run, one());

    assert!(matches!(result, Err(ApiError::Conflict(_))));
}

#[test]
fn empty_steps_and_bad_confidence_are_rejected() {
    let mut run = local_agent_run();
    assert!(matches!(
        apply_run_result(&mut run, result_request(Vec::new())),
        Err(ApiError::BadRequest(_))
    ));
    for bad in [1.5, -0.1, f64::NAN] {
        let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
        request.confidence = Some(bad);
        assert!(matches!(
            apply_run_result(&mut run, request),
            Err(ApiError::BadRequest(_))
        ));
    }
    assert!(run.steps.is_none());
}
