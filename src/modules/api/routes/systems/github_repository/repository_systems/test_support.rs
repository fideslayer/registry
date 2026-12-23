use super::*;
use axum::{http::HeaderMap, routing::post, Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;

pub(super) const VIEWABLE_ID: &str = "00000000-0000-0000-0000-0000000000c1";
pub(super) const HIDDEN_ID: &str = "00000000-0000-0000-0000-0000000000c2";

/// Returns the bearer token exactly as the caller sent it.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
}

/// `allowed` may do anything. `viewer` may view only `VIEWABLE_ID`. Other tokens are unknown.
pub(super) async fn fixture() -> (Arc<AppState>, String) {
    let auth_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth = auth_listener.local_addr().unwrap();
    let auth_routes = Router::new()
        .route(
            "/v1/verify",
            post(|headers: HeaderMap| async move {
                match bearer(&headers) {
                    Some("Bearer allowed" | "Bearer viewer") => Ok(Json(json!({
                        "user_id": "auth0|viewer", "auth0_sub": "auth0|viewer", "email": null,
                        "email_verified": true, "workspace_ids": ["workspace-main"],
                        "workspace_roles": {"workspace-main": "member"}
                    }))),
                    _ => Err(axum::http::StatusCode::UNAUTHORIZED),
                }
            }),
        )
        .route(
            "/v1/authorize",
            post(|headers: HeaderMap, Json(body): Json<Value>| async move {
                let allow = match bearer(&headers) {
                    Some("Bearer allowed") => true,
                    Some("Bearer viewer") => body["resource"]["resource_id"] == VIEWABLE_ID,
                    _ => false,
                };
                Json(json!({"allow": allow}))
            }),
        );
    tokio::spawn(async move { axum::serve(auth_listener, auth_routes).await.unwrap() });
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join("repository-systems"),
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
    for (id, name) in [(VIEWABLE_ID, "Viewable"), (HIDDEN_ID, "Hidden")] {
        let system = System {
            id: id.into(),
            name: name.into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        };
        save_system_for_test(&state, &system).expect("system");
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = crate::modules::api::routes::router::build_router(Arc::clone(&state));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (state, format!("http://{address}/api/v1"))
}
