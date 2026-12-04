use super::*;

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::items_after_statements,
    reason = "test-local mock handler keeps its request-capture state in the enclosing test"
)]
async fn system_view_delegates_to_auth_service_with_persisted_workspace() {
    use axum::{
        http::HeaderMap,
        routing::{get, post},
        Json, Router,
    };
    use std::sync::{Arc, Mutex};

    let authorization_request = Arc::new(Mutex::new(None));
    let captured_request = Arc::clone(&authorization_request);
    async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
        Json(
            serde_json::json!({"user_id":"internal-ofek","auth0_sub":"auth0|ofek","email":null,"email_verified":true,"workspace_ids":["workspace-main"]}),
        )
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new()
     .route("/v1/verify", post(verify))
     .route(
         "/v1/workspaces/workspace-main",
         get(|| async { Json(serde_json::json!({"id":"workspace-main"})) }),
     )
     .route("/v1/authorize", post(move |Json(body): Json<serde_json::Value>| {
                let captured_request = Arc::clone(&captured_request);
                async move {
                    *captured_request.lock().expect("request lock") = Some(body);
                    Json(serde_json::json!({"allow":true,"policy_id":"fideslayer.abac.v1","reason_code":"policy_allowed"}))
                }
            })))
        .await.expect("auth service");
    });
    let root = std::env::temp_dir().join(format!("fideslayer-system-view-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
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
            auth_service_url: format!("http://{address}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    {
        let mut db = state.lock_db().expect("db");
        tokio::task::block_in_place(|| db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ('00000000-0000-0000-0000-000000000001', 'Google', 'workspace-main', '2026-08-09T00:00:00Z')", &[]
        )).expect("system");
    }

    assert!(can_view_system(
        &state,
        &auth_test_support::auth_headers("viewer-token"),
        "00000000-0000-0000-0000-000000000001"
    )
    .await
    .expect("auth decision"));
    assert_eq!(
        *authorization_request.lock().expect("request lock"),
        Some(serde_json::json!({
            "action":"view","resource":{"resource_type":"system","resource_id":"00000000-0000-0000-0000-000000000001","workspace_id":"workspace-main"}, "context":{"mfa_required":false}
        }))
    );
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
