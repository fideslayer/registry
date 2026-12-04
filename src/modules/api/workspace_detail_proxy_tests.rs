use super::*;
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
