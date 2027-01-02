use super::*;

/// Needs `TEST_DATABASE_URL`; a review update after a submit must keep the submitted result.
#[test]
fn review_update_after_submit_keeps_submitted_result() {
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join(format!("run-update-keep-{}", std::process::id())),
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
        web_app_url: None,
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

    submit_run_result_state(
        &state,
        &run_id,
        result_request(vec![step("open", StepStatus::Passed, vec!["open.log"])]),
    )
    .expect("submit result");

    state
        .with_db(|db| {
            crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan(
                db,
                &run_id,
                &crate::modules::api::service_tests::runs_tests::plan_test_support::one_area_plan(),
                "2026-08-10T00:00:00Z",
            )
        })
        .expect("seed plan");

    let updated = state
        .with_db(|db| {
            update_run_locked(
                db,
                &run_id,
                "flow-1",
                UpdateRunRequest {
                    review_decision: Some(ReviewDecision::Pass),
                    review_note: Some("looks right".to_string()),
                },
                crate::modules::api::service::ReviewerKind::Human,
            )
        })
        .expect("review update");

    assert_eq!(updated.status, RunStatus::Done);
    assert_eq!(updated.review_decision, Some(ReviewDecision::Pass));
    let stored = state
        .with_db(|db| load_run(db, &run_id)?.ok_or(ApiError::NotFound))
        .expect("reload run");
    assert_eq!(stored.run.status, RunStatus::Done);
    assert_eq!(stored.run.report.as_deref(), Some("checked"));
    assert_eq!(stored.run.confidence, Some(0.9));
    assert_eq!(stored.run.review_decision, Some(ReviewDecision::Pass));
}
