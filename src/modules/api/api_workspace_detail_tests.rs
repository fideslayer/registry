use super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};

use axum::{http::HeaderMap, routing::get, Json, Router};
use std::sync::{Arc, Mutex};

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
