use super::*;
use axum::{http::HeaderMap, routing::post, Json, Router};
use reqwest::StatusCode;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};

/// The service key that the cleanup route accepts in these tests.
pub(super) const KEY: &str = "operator-key";

/// A Registry on loopback with a fake Auth Service: ids that start with `ws-gone` do not exist and ids that start with `ws-silent` get no answer.
pub(super) struct Harness {
    pub(super) state: Arc<AppState>,
    base: String,
    /// Makes the fake Auth Service answer 500.
    pub(super) auth_down: Arc<AtomicBool>,
    /// Existence calls that reached the fake Auth Service.
    pub(super) auth_calls: Arc<AtomicUsize>,
}

pub(super) async fn harness() -> Harness {
    let (down, calls) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
    let (down_in, calls_in) = (Arc::clone(&down), Arc::clone(&calls));
    let auth = Router::new().route("/v1/service/workspaces/existence", post(move |headers: HeaderMap, Json(body): Json<Value>| async move {
        calls_in.fetch_add(1, Ordering::SeqCst);
        let key = headers.get("x-auth-service-key").and_then(|value| value.to_str().ok());
        if key != Some("registry-secret") { return Err(StatusCode::UNAUTHORIZED); }
        if down_in.load(Ordering::SeqCst) { return Err(StatusCode::INTERNAL_SERVER_ERROR); }
        let ids = body["workspace_ids"].as_array().expect("ids");
        assert!(ids.len() <= 200, "chunks of at most 200");
        Ok(Json(json!({"workspaces": ids.iter().filter(|id| !id.as_str().unwrap_or_default().starts_with("ws-silent")).map(|id| json!({"workspace_id": id,
            "exists": !id.as_str().unwrap_or_default().starts_with("ws-gone")})).collect::<Vec<_>>()})))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, auth).await.unwrap() });
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(), database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join("orphans"),
        manager_base_url: "http://127.0.0.1:5790".to_string(), api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None, langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true, mcp_mutating_tools_enabled: false, mcp_require_auth: false,
        mcp_api_key: Some(KEY.to_string()), mcp_gateway_context_secret: None,
        user_management: UserManagementSettings { auth_service_url: auth_url, auth_service_api_key: "registry-secret".to_string() },
        cors_allowed_origins: Vec::new(), web_app_url: None,
    };
    let state = Arc::new(AppState::new(settings).expect("state"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let router = crate::modules::api::routes::router::build_router(Arc::clone(&state));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    Harness { state, base, auth_down: down, auth_calls: calls }
}

impl Harness {
    /// Gives the Workspace one System row.
    pub(super) fn add(&self, workspace: &str) {
        let id = uuid::Uuid::new_v4();
        self.state.with_db(|db| {
            db.execute("INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, 'S', $2, 'now')", &[&id, &workspace])?;
            Ok(())
        }).expect("seed");
    }

    /// How many System rows the Workspace has.
    pub(super) fn rows(&self, workspace: &str) -> i64 {
        self.state.with_db(|db| Ok(db.query_one("SELECT COUNT(*) FROM systems WHERE workspace_id = $1", &[&workspace])?.get(0))).expect("count")
    }

    /// Posts to the cleanup route with an optional key and body.
    pub(super) async fn call(&self, key: Option<&str>, body: Option<&str>) -> (StatusCode, Value) {
        let mut request = reqwest::Client::new().post(format!("{}/admin/orphaned-workspaces", self.base));
        if let Some(key) = key { request = request.header("x-mcp-api-key", key); }
        if let Some(body) = body { request = request.header("content-type", "application/json").body(body.to_string()); }
        let response = request.send().await.unwrap();
        (response.status(), response.json().await.unwrap_or(Value::Null))
    }
}
