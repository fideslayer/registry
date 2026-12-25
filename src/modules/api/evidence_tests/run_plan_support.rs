use super::*;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan;

/// A saved plan with the given number of covered areas.
pub(super) fn plan_with_areas(count: usize) -> RunPlan {
    let mut plan = super::super::runs_tests::plan_test_support::one_area_plan();
    let area = plan.areas[0].clone();
    plan.areas = (0..count)
        .map(|index| PlanArea {
            id: format!("area-{index}"),
            ..area.clone()
        })
        .collect();
    plan
}

/// Builds a test state whose database holds run-1 and the given saved plan, if any.
pub(super) fn seeded_state(auth_url: String, tag: &str, plan: Option<RunPlan>) -> AppState {
    let root = std::env::temp_dir().join(format!(
        "fideslayer-evidence-plan-{tag}-{}",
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
            auth_service_url: auth_url,
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state = AppState::new(settings).expect("app state created");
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
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
        if let Some(plan) = plan {
            save_plan(&mut db, "run-1", &plan, "2026-12-17T00:00:00Z").expect("plan saved");
        }
    }
    state
}

/// Reads the evidence of run-1 as JSON, saving the given plan first when there is one.
pub(super) fn evidence_json(plan: Option<RunPlan>, tag: &str) -> serde_json::Value {
    let auth_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("auth port");
    auth_listener.set_nonblocking(true).expect("nonblocking");
    let auth = auth_listener.local_addr().expect("auth address");
    let state = std::sync::Arc::new(seeded_state(format!("http://{auth}"), tag, plan));
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer user-token".parse().unwrap(),
    );
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::from_std(auth_listener).expect("auth listener");
        let auth_routes = axum::Router::new().route(
            "/v1/authorize",
            axum::routing::post(|| async { axum::Json(serde_json::json!({"allow": true})) }),
        );
        tokio::spawn(async move { axum::serve(listener, auth_routes).await.unwrap() });
        let evidence = evidence_bundle(&state, &headers, "run-1")
            .await
            .expect("evidence bundle");
        serde_json::to_value(evidence).expect("serializes")
    })
}
