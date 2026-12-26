#[test]
fn submit_run_result_tool_accepts_null_usage_and_stores_none() {
    let state = submit_state("usage-null", true, Some("k"));
    {
        let mut db = state.lock_db().expect("db lock");
        let system_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("uuid");
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
            &[&system_id, &"Marketing", &"workspace-main", &"2026-01-01T00:00:00Z"],
        )
        .expect("system saved");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        let mut stored = stored_run_for_test();
        stored.run.id = "run-null".to_string();
        stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
        stored.run.status = RunStatus::Ready;
        save_run_for_test(&mut db, &stored).expect("run saved");
        drop(db);
    }
    let steps = serde_json::json!([{ "key": "open", "status": "passed", "evidence": [] }]);
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let args = serde_json::json!({ "run_id": "run-null", "steps": steps, "usage": null });
    rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, None)).expect("null usage call works");
    let stored = state.with_db(|db| load_run(db, "run-null")).expect("load").expect("run");
    assert_eq!(stored.run.usage, None);
    assert!(stored.run.steps.is_some());
}

#[test]
fn submit_run_result_tool_schema_allows_null_usage() {
    let mut settings = mcp_test_settings(std::env::temp_dir().join("fideslayer-mcp-schema-null-usage"));
    settings.mcp_mutating_tools_enabled = true;
    let tool = mcp_tools(&settings)
        .into_iter()
        .find(|tool| tool.name == "submit_run_result")
        .expect("submit_run_result tool");
    assert_eq!(tool.input_schema["properties"]["usage"]["type"], serde_json::json!(["object", "null"]));
}
