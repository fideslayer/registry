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

/// Needs `TEST_DATABASE_URL`; two concurrent submits must yield one success and one conflict.
#[test]
fn concurrent_submits_allow_exactly_one_result() {
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join(format!("run-result-race-{}", std::process::id())),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: "http://127.0.0.1:1".to_string(),
            auth_service_api_key: "unused".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    };
    let state = AppState::new(settings).expect("state");
    let run = local_agent_run();
    let run_id = run.id.clone();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[
                    &"flow-1",
                    &r#"{"id":"flow-1","name":"Flow","created_at":"2026-08-10T00:00:00Z"}"#,
                    &"2026-08-10T00:00:00Z",
                ],
            )?;
            Ok(())
        })
        .expect("seed flow");
    state
        .with_db(|db| {
            save_run(
                db,
                &StoredRun {
                    run,
                    manager_current: None,
                    manager_last_result: None,
                    manager_langsmith: None,
                    trace_id: None,
                    traceparent: None,
                    harness_job_id: None,
                    child_results: None,
                },
            )
        })
        .expect("seed run");

    let results: Vec<_> = std::thread::scope(|scope| {
        let submit = || {
            let request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
            submit_run_result_state(&state, &run_id, request)
        };
        let first = scope.spawn(submit);
        let second = scope.spawn(submit);
        vec![
            first.join().expect("thread"),
            second.join().expect("thread"),
        ]
    });

    assert_eq!(results.iter().filter(|outcome| outcome.is_ok()).count(), 1);
    assert!(results
        .iter()
        .any(|outcome| matches!(outcome, Err(ApiError::Conflict(_)))));
}
