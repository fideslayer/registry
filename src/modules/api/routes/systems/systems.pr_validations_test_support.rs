use super::pr_validations_auth_mock::auth_routes;
use super::*;
use reqwest::StatusCode;
use serde_json::{json, Value};
use std::sync::Arc;

pub(super) const SYSTEM_ID: &str = "00000000-0000-0000-0000-0000000000a1";
pub(super) const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-0000000000a2";
pub(super) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// Calls the verdict endpoint for one System with a GitHub Actions token and query string.
pub(super) async fn get(
    base: &str,
    system_id: &str,
    token: &str,
    query: &str,
) -> (StatusCode, Value) {
    let url = format!("{base}/systems/{system_id}/pr-validations{query}");
    let response = reqwest::Client::new()
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        response.json::<Value>().await.unwrap_or(Value::Null),
    )
}

/// Starts Auth Service and Registry on loopback and seeds two Systems in one workspace.
pub(super) async fn fixture() -> (Arc<AppState>, String) {
    fixture_with_web_app_url(None).await
}

/// Like `fixture`, with `WEB_APP_URL` passed through the same validation the server applies.
pub(super) async fn fixture_with_web_app_url(web_app_url: Option<&str>) -> (Arc<AppState>, String) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, auth_routes()).await.unwrap() });
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join("pr-validations"),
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
        web_app_url: crate::modules::api::service_tests::web_app_base_for_test(web_app_url),
    };
    let state = AppState::new(settings).expect("state");
    let state = Arc::new(state.with_webhook_secret(Some("webhook-test-secret".to_string())));
    for (id, name) in [(SYSTEM_ID, "Checkout"), (OTHER_SYSTEM_ID, "Billing")] {
        let system = System {
            id: id.into(),
            name: name.into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
        };
        save_system_for_test(&state, &system).expect("system");
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = crate::modules::api::routes::router::build_router(Arc::clone(&state));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (state, format!("http://{address}/api/v1"))
}

/// Links a System to a GitHub repository through the existing link endpoint.
pub(super) async fn link(base: &str, system_id: &str, repository_id: &str, repository: &str) {
    let url = format!("{base}/systems/{system_id}/github-repository");
    let body = json!({"repository_id": repository_id, "repository": repository});
    super::system_github_repository_test_support::put(
        &url,
        "allowed",
        body,
        reqwest::StatusCode::OK,
    )
    .await;
}
