use super::pr_validations_auth_mock::auth_routes;
#[path = "user_auth_mock.rs"]
mod user_auth_mock;
use super::*;
use reqwest::StatusCode;
use serde_json::Value;
use std::sync::Arc;

pub(crate) const SYSTEM_ID: &str = "00000000-0000-0000-0000-0000000000a1";
pub(crate) const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-0000000000a2";
pub(crate) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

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
    let mut body = response.json::<Value>().await.unwrap_or(Value::Null);
    // A missing verdict also carries the error contract; `trace_id` is random, so check and drop it.
    if let Some(reason) = body.get("reason").cloned() {
        let fields = body.as_object_mut().unwrap();
        assert_eq!(fields.remove("code"), Some(reason));
        assert!(fields.remove("error").is_some() && fields.remove("trace_id").is_some());
    }
    (status, body)
}

/// Starts Auth Service and Registry on loopback and seeds two Systems in one workspace.
pub(crate) async fn fixture() -> (Arc<AppState>, String) {
    fixture_with_web_app_url(None, Some("webhook-test-secret")).await
}

/// Like `fixture`, with `WEB_APP_URL` passed through the same validation the server applies.
pub(crate) async fn fixture_with_web_app_url(
    web_app_url: Option<&str>,
    secret: Option<&str>,
) -> (Arc<AppState>, String) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, auth_routes().merge(user_auth_mock::user_routes()))
            .await
            .unwrap();
    });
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
    let state = Arc::new(state.with_webhook_secret(secret.map(str::to_string)));
    for (id, name) in [(SYSTEM_ID, "Checkout"), (OTHER_SYSTEM_ID, "Billing")] {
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

pub(crate) use super::system_github_repository_test_support::link;
