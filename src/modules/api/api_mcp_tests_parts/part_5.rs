
fn signed_headers(workspace: &str) -> HeaderMap {
    let issued_at = crate::modules::api::clock::now_unix();
    let payload = format!("v1\nuser-1\n{workspace}\n{issued_at}\nn1");
    let mut mac = <hmac::Hmac<sha2::Sha256> as hmac::KeyInit>::new_from_slice(b"gw-secret")
        .expect("hmac key");
    hmac::Mac::update(&mut mac, payload.as_bytes());
    let signature = hex::encode(hmac::Mac::finalize(mac).into_bytes());
    let mut headers = api_key_only_headers();
    for (name, value) in [
        ("x-fideslayer-context-version", "v1".to_string()),
        ("x-fideslayer-context-sub", "user-1".to_string()),
        ("x-fideslayer-context-workspace-id", workspace.to_string()),
        ("x-fideslayer-context-issued-at", issued_at.to_string()),
        ("x-fideslayer-context-nonce", "n1".to_string()),
        ("x-fideslayer-context-signature", signature),
    ] {
        headers.insert(name, value.parse().expect("header"));
    }
    headers
}

fn api_key_only_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("x-mcp-api-key", "k".parse().expect("key"));
    headers
}

#[test]
fn mcp_submit_run_result_requires_owning_workspace() {
    let root = std::env::temp_dir().join(format!("fideslayer-mcp-owner-{}", std::process::id()));
    let mut settings = mcp_test_settings(root.join("artifacts"));
    settings.mcp_mutating_tools_enabled = true;
    settings.mcp_require_auth = true;
    settings.mcp_api_key = Some("k".to_string());
    settings.mcp_gateway_context_secret = Some("gw-secret".to_string());
    let state = std::sync::Arc::new(AppState::new(settings).expect("app state created"));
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
    let args = serde_json::json!({ "run_id": "run-1", "steps": [{ "key": "open", "status": "passed", "evidence": [] }] });
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let call = |workspace: &str| {
        let headers = signed_headers(workspace);
        let principal = mcp_route::authorize_tool(&state, &headers, "submit_run_result")
            .expect("signed context verifies");
        rt.block_on(mcp_tool_call(&state, "submit_run_result", &args, principal.as_ref()))
    };

    let missing = mcp_route::authorize_tool(&state, &api_key_only_headers(), "submit_run_result");
    assert_eq!(missing.expect_err("no context").code, -32000);
    assert_eq!(call("workspace-other").expect_err("other workspace").code, -32000);
    let unchanged = state.with_db(|db| load_run(db, "run-1")).expect("load").expect("run");
    assert!(unchanged.run.steps.is_none());
    assert!(call("workspace-main").is_ok());
}
