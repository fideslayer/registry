use super::*;

#[test]
fn stored_run_deserializes_every_review_decision() {
    for (value, decision) in [
        ("pass", ReviewDecision::Pass),
        ("block", ReviewDecision::Block),
        ("exception", ReviewDecision::Exception),
    ] {
        let stored: StoredRun = serde_json::from_value(serde_json::json!({
            "id": "run-1", "flow_id": "flow-1", "status": "blocked", "confidence": null,
            "agent_result": null, "agent_summary": null, "report": "Checkout failed before payment.",
            "blocked_bucket": "product_bug", "review_decision": value,
            "review_note": "Do not ship checkout regression.", "created_at": "2026-07-26T00:00:00Z",
            "finished_at": null, "reviewed_at": "2026-07-26T01:00:00Z", "manager_current": null,
            "manager_last_result": null, "manager_langsmith": null
        }))
        .expect("stored run should deserialize a documented review decision");
        assert_eq!(stored.run.review_decision, Some(decision));
    }
}

#[test]
fn mcp_review_records_agent_reviewer_kind() {
    let root =
        std::env::temp_dir().join(format!("fideslayer-reviewer-kind-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: true,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state = AppState::new(settings).expect("app state created");
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
    }
    let run =
        review_run_state(&state, "run-1", ReviewDecision::Pass, None).expect("MCP review recorded");
    assert_eq!(run.reviewer_kind, Some(ReviewerKind::Agent));
}
