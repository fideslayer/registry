use super::*;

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
