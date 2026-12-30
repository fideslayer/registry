
fn submit_state(name: &str, mutating: bool, api_key: Option<&str>) -> std::sync::Arc<AppState> {
    let root = std::env::temp_dir().join(format!("fideslayer-mcp-{name}-{}", std::process::id()));
    let mut settings = mcp_test_settings(root.join("artifacts"));
    settings.mcp_mutating_tools_enabled = mutating;
    settings.mcp_require_auth = false;
    settings.mcp_api_key = api_key.map(str::to_string);
    std::sync::Arc::new(AppState::new(settings).expect("app state created"))
}

#[test]
fn submit_run_result_tool_applies_once_for_ready_local_agent_run() {
    let state = submit_state("submit", true, Some("k"));
    let mut stored = stored_run_for_test();
    stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
    stored.run.status = RunStatus::Ready;
    {
        let mut db = state.lock_db().expect("db lock");
        let system_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("uuid");
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
            &[&system_id, &"Marketing", &"workspace-main", &"2026-01-01T00:00:00Z"],
        )
        .expect("system saved");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        save_run_for_test(&mut db, &stored).expect("run saved");
        drop(db);
    }
    let args = serde_json::json!({
        "run_id": "run-1",
        "steps": [{ "key": "open", "status": "passed", "evidence": ["shot"] }],
        "report": "ok"
    });
    let rt = tokio::runtime::Runtime::new().expect("runtime");

    let first = rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, None));
    let json = &first.expect("first call works")["content"][0]["json"]["run"];
    assert_eq!(json["status"], "done");
    assert!(rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, None)).is_err());
    let bad = serde_json::json!({ "run_id": "run-1", "steps": "nope" });
    let bad = rt.block_on(mcp_tool_call(&state, "submit_run_result", &bad, None));
    assert_eq!(bad.expect_err("bad steps").code, -32602);
}

#[test]
fn submit_run_result_tool_stores_usage_and_rejects_counts_over_limit() {
    let state = submit_state("usage", true, Some("k"));
    {
        let mut db = state.lock_db().expect("db lock");
        let system_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("uuid");
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
            &[&system_id, &"Marketing", &"workspace-main", &"2026-01-01T00:00:00Z"],
        )
        .expect("system saved");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        for id in ["run-1", "run-2"] {
            let mut stored = stored_run_for_test();
            stored.run.id = id.to_string();
            stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
            stored.run.status = RunStatus::Ready;
            save_run_for_test(&mut db, &stored).expect("run saved");
        }
        drop(db);
    }
    let steps = serde_json::json!([{ "key": "open", "status": "passed", "evidence": [] }]);
    let rt = tokio::runtime::Runtime::new().expect("runtime");

    let usage = serde_json::json!({ "tool_calls": 37, "tokens": 48200 });
    let args = serde_json::json!({ "run_id": "run-1", "steps": steps, "usage": usage });
    rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, None)).expect("usage call works");
    let stored = state.with_db(|db| load_run(db, "run-1")).expect("load").expect("run");
    assert_eq!(
        stored.run.usage,
        Some(serde_json::from_value(usage).expect("usage parses"))
    );

    let over = serde_json::json!({ "tool_calls": 1_000_000_001 });
    let args = serde_json::json!({ "run_id": "run-2", "steps": steps, "usage": over });
    let rejected = rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, None));
    assert_eq!(rejected.expect_err("over limit").code, -32099);
    let unchanged = state.with_db(|db| load_run(db, "run-2")).expect("load").expect("run");
    assert_eq!(unchanged.run.usage, None);
    assert!(unchanged.run.steps.is_none());
}

#[test]
fn submit_run_result_requires_enabled_mutating_tools_and_api_key() {
    let mut headers = HeaderMap::new();
    let disabled = submit_state("auth-off", false, Some("k"));
    let off = mcp_route::authorize_tool(&disabled, &headers, "submit_run_result");
    assert_eq!(off.expect_err("disabled").code, -32601);

    let enabled = submit_state("auth-on", true, Some("k"));
    let missing = mcp_route::authorize_tool(&enabled, &headers, "submit_run_result");
    assert_eq!(missing.expect_err("missing key").code, -32000);
    headers.insert("x-mcp-api-key", "wrong".parse().expect("header"));
    assert!(mcp_route::authorize_tool(&enabled, &headers, "submit_run_result").is_err());
    headers.insert("x-mcp-api-key", "k".parse().expect("header"));
    assert!(mcp_route::authorize_tool(&enabled, &headers, "submit_run_result").is_ok());
}
