use super::*;
use axum::{http::HeaderMap, routing::post, Json, Router};
use std::sync::Arc;

pub(super) const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

pub(super) async fn fixture() -> (Arc<AppState>, String) {
    let auth = workspace_proxy_test_support::spawn_auth_service(Router::new().route(
        "/v1/authorize",
        post(|headers: HeaderMap, Json(body): Json<Value>| async move {
            assert_eq!(body["resource"]["workspace_id"], "workspace-main");
            Json(serde_json::json!({"allow": headers.get("authorization").is_some_and(|value| value == "Bearer allowed")}))
        }),
    )).await;
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join("system-delete-audit"),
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
            auth_service_url: format!("http://{auth}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state = Arc::new(AppState::new(settings).expect("state"));
    let system = System {
        id: SYSTEM_ID.to_string(),
        name: "Disposable".to_string(),
        workspace_id: "workspace-main".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
        plan_approval: Default::default(),
    };
    save_system_for_test(&state, &system).expect("system");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = crate::modules::api::routes::router::build_router(Arc::clone(&state));
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    (state, format!("http://{address}/api/v1"))
}
pub(super) fn seed_relations(state: &AppState) {
    state.with_db(|db| {
        let id = uuid::Uuid::parse_str(SYSTEM_ID).unwrap();
        db.execute("INSERT INTO environments (system_id, environment_key, name, initial_prompt, created_at) VALUES ($1, 'proof', 'proof', 'Do not run', 'original')", &[&id])?;
        db.execute("INSERT INTO system_members (system_id, user_id, role, created_at) VALUES ($1, 'owner', '\"owner\"', 'original')", &[&id])?;
        Ok(())
    }).unwrap();
}

pub(super) async fn create_report_fixture(base: &str) -> String {
    let response = reqwest::Client::new()
        .post(format!("{base}/reports"))
        .bearer_auth("allowed")
        .json(&serde_json::json!({
            "system_id": SYSTEM_ID, "name": "Audit report", "description": null,
            "template": {"blocks": []}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    response.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

pub(super) fn report_audit(state: &AppState, id: &str) -> String {
    state
        .with_db(|db| {
            Ok(db
                .query_one(
                    "SELECT row_to_json(reports)::text FROM reports WHERE id = $1",
                    &[&id],
                )?
                .get(0))
        })
        .unwrap()
}
