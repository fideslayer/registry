
fn submit_state(name: &str, mutating: bool, api_key: Option<&str>) -> AppState {
    let root = std::env::temp_dir().join(format!("fideslayer-mcp-{name}-{}", std::process::id()));
    let mut settings = mcp_test_settings(root.join("artifacts"));
    settings.mcp_mutating_tools_enabled = mutating;
    settings.mcp_require_auth = false;
    settings.mcp_api_key = api_key.map(str::to_string);
    AppState::new(settings).expect("app state created")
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
