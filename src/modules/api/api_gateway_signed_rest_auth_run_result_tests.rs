// Write path: POST /api/v1/runs/{run_id}/result (load_authorized_run -> TriggerRun)

async fn submit_as(
    workspace: &str,
    name: &str,
    allow: bool,
) -> (Result<Run, ApiError>, Option<Vec<RunStepResult>>) {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", allow)).await;
    let state = state_for(auth_address, name);
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let mut stored = stored_run_for_test();
    stored.run.flow_id = "flow-checkout".to_string();
    stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
    stored.run.status = RunStatus::Ready;
    state.with_db(|db| save_run_for_test(db, &stored)).expect("run saved");
    let request = SubmitRunResultRequest {
        steps: vec![RunStepResult { key: "open".to_string(), status: StepStatus::Passed, duration_ms: None, note: None, evidence: Vec::new(), evidence_kinds: Vec::new() }],
        report: None,
        agent_summary_spans: None,
        report_answers: None,
        confidence: None,
        usage: None,
    };
    let result = submit_run_result(
        axum::extract::State(Arc::clone(&state)),
        Path("run-1".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", workspace, now(), name),
        Json(request),
    )
    .await
    .map(|Json(run)| run);
    let steps = state.with_db(|db| load_run(db, "run-1")).expect("load").expect("run").run.steps;
    server.abort();
    drop_state(state);
    (result, steps)
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_result_rejects_other_workspace_and_leaves_run_unchanged() {
    let (result, steps) = submit_as("workspace-other", "result-other", true).await;

    assert!(matches!(result, Err(ApiError::Forbidden)), "{result:?}");
    assert!(steps.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_result_accepts_owning_workspace() {
    let (result, steps) = submit_as("workspace-main", "result-owner", true).await;

    assert!(result.is_ok(), "{result:?}");
    assert!(steps.is_some());
}
