use super::*;

/// Reviews a stored Run with the given evidence strength pass; returns the state and the outcome.
fn review_pass_with(
    strength: Option<&str>,
    tag: &str,
) -> (std::sync::Arc<AppState>, Result<(), String>) {
    // The sync Postgres client must not start inside a Tokio runtime, so only the async call runs in one.
    let auth_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("auth port");
    auth_listener.set_nonblocking(true).expect("nonblocking");
    let auth = auth_listener.local_addr().expect("auth address");
    let root = std::env::temp_dir().join(format!(
        "fideslayer-rest-reviewer-{tag}-{}",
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
        web_app_url: None,
    };
    let state = std::sync::Arc::new(AppState::new(settings).expect("app state created"));
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-000000000001".into(),
            name: "Checkout".into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("system saved");
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        let mut stored = stored_run_for_test();
        stored.run.status = RunStatus::Done;
        stored.run.evidence_strength = strength.map(str::to_string);
        save_run_for_test(&mut db, &stored).expect("run saved");
        crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan(
            &mut db,
            "run-1",
            &super::plan_test_support::one_area_plan(),
            "2026-12-17T00:00:00Z",
        )
        .expect("plan saved");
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
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
    });
    (state, recorded)
}

#[test]
fn rest_review_records_agent_reviewer_kind() {
    let (state, recorded) = review_pass_with(Some("standard"), "kind");
    assert!(recorded.is_ok(), "{:?}", recorded.err());
    let run = state
        .with_db(|db| load_run(db, "run-1"))
        .expect("load")
        .expect("run")
        .run;
    assert_eq!(run.reviewer_kind, Some(ReviewerKind::Agent));
}

#[test]
fn run_response_carries_the_saved_plan_only_when_attached() {
    let response = |plan| {
        serde_json::to_value(
            crate::modules::api::run_response::RunResponse::new(
                stored_run_for_test().run,
                crate::modules::api::action_origin::WriteOrigin::unknown(),
                (None, None),
            )
            .with_plan(plan),
        )
        .expect("serializes")
    };
    assert!(response(None).get("plan").is_none());
    let with = response(Some(super::plan_test_support::one_area_plan()));
    assert_eq!(with["plan"]["areas"][0]["decision"], "covered");
}

#[test]
fn a_run_with_passed_steps_and_no_evidence_cannot_be_reviewed_pass() {
    let (state, recorded) = review_pass_with(Some("none"), "none");
    let error = recorded.expect_err("pass refused");
    assert!(error.contains("no evidence"), "{error}");
    let run = state
        .with_db(|db| load_run(db, "run-1"))
        .expect("load")
        .expect("run")
        .run;
    assert_eq!(run.reviewer_kind, None);
}

#[test]
fn an_agent_cannot_pass_a_run_with_weak_evidence_and_unknown_starter() {
    let (_state, recorded) = review_pass_with(Some("weaker"), "weaker");
    let error = recorded.expect_err("pass refused");
    assert!(error.contains("person review required"), "{error}");
}
