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

#[test]
fn rest_review_records_agent_reviewer_kind() {
    // The sync Postgres client must not start inside a Tokio runtime, so only the async call runs in one.
    let auth_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("auth port");
    auth_listener.set_nonblocking(true).expect("nonblocking");
    let auth = auth_listener.local_addr().expect("auth address");
    let root = std::env::temp_dir().join(format!(
        "fideslayer-rest-reviewer-kind-{}",
        std::process::id()
    ));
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
        user_management: UserManagementSettings {
            auth_service_url: format!("http://{auth}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    };
    let state = std::sync::Arc::new(AppState::new(settings).expect("app state created"));
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-000000000001".into(),
            name: "Checkout".into(),
            workspace_id: "workspace-main".into(),
        },
    )
    .expect("system saved");
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
    }
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer user-token".parse().unwrap(),
    );
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let recorded = runtime.block_on(async {
        let listener = tokio::net::TcpListener::from_std(auth_listener).expect("auth listener");
        let auth_routes = axum::Router::new().route(
            "/v1/authorize",
            axum::routing::post(|| async { axum::Json(serde_json::json!({"allow": true})) }),
        );
        tokio::spawn(async move { axum::serve(listener, auth_routes).await.unwrap() });
        review_run(
            axum::extract::State(std::sync::Arc::clone(&state)),
            axum::extract::Path("run-1".to_string()),
            headers,
            axum::Json(ReviewRequest {
                decision: ReviewDecision::Pass,
                note: None,
            }),
        )
        .await
        .map(|axum::Json(run)| run)
    });
    assert!(recorded.is_ok(), "{:?}", recorded.err());
    let run = state
        .with_db(|db| load_run(db, "run-1"))
        .expect("load")
        .expect("run")
        .run;
    assert_eq!(run.reviewer_kind, Some(ReviewerKind::Agent));
}
