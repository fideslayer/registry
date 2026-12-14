use super::*;

/// Needs `TEST_DATABASE_URL`; usage is written to its columns and read back by `load_run`.
#[test]
fn stored_usage_writes_columns_and_loads_back() {
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join(format!("run-usage-{}", std::process::id())),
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
    let mut run = local_agent_run();
    run.usage = Some(
        serde_json::from_value(serde_json::json!({"tool_calls": 37, "tokens": 48200}))
            .expect("usage parses"),
    );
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

    let columns: (Option<i64>, Option<i64>) = state
        .with_db(|db| {
            let row = db.query_one(
                "SELECT usage_tool_calls, usage_tokens FROM runs WHERE id = $1",
                &[&run_id],
            )?;
            Ok((row.get(0), row.get(1)))
        })
        .expect("columns read");
    let loaded = state
        .with_db(|db| load_run(db, &run_id)?.ok_or(ApiError::NotFound))
        .expect("run loads");

    assert_eq!(columns, (Some(37), Some(48_200)));
    assert_eq!(
        loaded.run.usage,
        Some(
            serde_json::from_value(serde_json::json!({"tool_calls": 37, "tokens": 48200}))
                .expect("usage parses")
        )
    );
}
