use super::super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};
use axum::{routing::post, Json, Router};
use std::sync::{Arc, Mutex};

#[tokio::test(flavor = "multi_thread")]
async fn create_workspace_proxies_the_request_body_to_auth_service() {
    let received = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&received);
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces",
        post(move |Json(body): Json<serde_json::Value>| {
            let recorded = Arc::clone(&recorded);
            async move {
                *recorded.lock().expect("body lock") = Some(body);
                Json(serde_json::json!({"id": "workspace-new", "name": "Guidde"}))
            }
        }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .post(format!("http://{registry_address}/api/v1/workspaces"))
        .bearer_auth("caller-token")
        .json(&serde_json::json!({"name": "Guidde"}))
        .send()
        .await
        .expect("workspace create response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(
        response
            .json::<serde_json::Value>()
            .await
            .expect("workspace create JSON"),
        serde_json::json!({"id": "workspace-new", "name": "Guidde"})
    );
    assert_eq!(
        received.lock().expect("body lock").take(),
        Some(serde_json::json!({"name": "Guidde"}))
    );
}
