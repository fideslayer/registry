use super::*;

use axum::{http::HeaderMap, Json, Router};
use std::sync::Arc;

/// Minimal Auth Service identity projection used by the registry auth guard.
pub(super) async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "user_id": "internal-ofek", "auth0_sub": "auth0|ofek", "email": null,
        "email_verified": true, "workspace_ids": []
    }))
}

/// Starts a registry bound to the given Auth Service address and returns its address.
pub(super) async fn spawn_registry(auth_address: std::net::SocketAddr) -> std::net::SocketAddr {
    let root = std::env::temp_dir().join(format!(
        "fideslayer-workspace-detail-{}",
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
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: format!("http://{auth_address}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state =
        Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("registry state"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("registry listener");
    let address = listener.local_addr().expect("registry address");
    tokio::spawn(async move {
        axum::serve(
            listener,
            crate::modules::api::routes::router::build_router(state),
        )
        .await
        .expect("registry service");
    });
    address
}

/// Starts an Auth Service mock exposing `/v1/verify` plus the given Workspace detail route.
pub(super) async fn spawn_auth_service(workspaces: Router) -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    tokio::spawn(async move {
        axum::serve(
            listener,
            workspaces.route("/v1/verify", axum::routing::post(verify)),
        )
        .await
        .expect("auth service");
    });
    address
}
