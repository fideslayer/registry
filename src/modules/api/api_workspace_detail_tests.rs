use super::*;

use axum::{http::HeaderMap, routing::get, Json, Router};
use std::sync::{Arc, Mutex};

/// Minimal Auth Service identity projection used by the registry auth guard.
async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "user_id": "internal-ofek", "auth0_sub": "auth0|ofek", "email": null,
        "email_verified": true, "workspace_ids": []
    }))
}

/// Starts a registry bound to the given Auth Service address and returns its address.
async fn spawn_registry(auth_address: std::net::SocketAddr) -> std::net::SocketAddr {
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
async fn spawn_auth_service(workspaces: Router) -> std::net::SocketAddr {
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

#[tokio::test(flavor = "multi_thread")]
async fn workspace_detail_proxies_auth_service_without_exposing_service_key() {
    let forwarded_headers = Arc::new(Mutex::new(None));
    let recorded_headers = Arc::clone(&forwarded_headers);
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        get(move |headers: HeaderMap| {
            let recorded_headers = Arc::clone(&recorded_headers);
            async move {
                *recorded_headers.lock().expect("headers lock") = Some(headers);
                Json(serde_json::json!({"id": "workspace-main", "name": "Main"}))
            }
        }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .get(format!(
            "http://{registry_address}/api/v1/workspaces/workspace-main"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace detail response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert!(response.headers().get("x-auth-service-key").is_none());
    assert_eq!(
        response
            .json::<serde_json::Value>()
            .await
            .expect("workspace detail JSON"),
        serde_json::json!({"id": "workspace-main", "name": "Main"})
    );
    let headers = forwarded_headers
        .lock()
        .expect("headers lock")
        .take()
        .expect("workspace detail request");
    assert_eq!(
        headers
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer caller-token")
    );
    assert_eq!(
        headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok()),
        Some("registry-secret")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn workspace_detail_percent_encodes_the_workspace_identifier() {
    let forwarded_path = Arc::new(Mutex::new(None));
    let recorded_path = Arc::clone(&forwarded_path);
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        get(
            move |axum::extract::Path(workspace_id): axum::extract::Path<String>| {
                let recorded_path = Arc::clone(&recorded_path);
                async move {
                    *recorded_path.lock().expect("path lock") = Some(workspace_id);
                    Json(serde_json::json!({"id": "workspace/main", "name": "Main"}))
                }
            },
        ),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .get(format!(
            "http://{registry_address}/api/v1/workspaces/workspace%2Fmain"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace detail response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(
        forwarded_path.lock().expect("path lock").take(),
        Some("workspace/main".to_string())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn workspace_detail_maps_auth_service_not_found_to_not_found() {
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        get(|| async { axum::http::StatusCode::NOT_FOUND }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .get(format!(
            "http://{registry_address}/api/v1/workspaces/missing-workspace"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace detail response");

    assert_eq!(response.status(), reqwest::StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn workspace_detail_maps_auth_service_forbidden_to_forbidden() {
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        get(|| async { axum::http::StatusCode::FORBIDDEN }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .get(format!(
            "http://{registry_address}/api/v1/workspaces/forbidden-workspace"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace detail response");

    assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
}
