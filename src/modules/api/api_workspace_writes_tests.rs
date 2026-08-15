use super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};

use axum::{
    extract::Path,
    routing::{patch, post},
    Json, Router,
};
use std::sync::{Arc, Mutex};

/// Captures the JSON body Auth Service received for a proxied write.
type CapturedBody = Arc<Mutex<Option<serde_json::Value>>>;

#[tokio::test(flavor = "multi_thread")]
async fn create_workspace_proxies_the_request_body_to_auth_service() {
    let received: CapturedBody = Arc::new(Mutex::new(None));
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

#[tokio::test(flavor = "multi_thread")]
async fn update_workspace_proxies_a_patch_with_the_encoded_identifier() {
    let received: CapturedBody = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&received);
    let seen_id = Arc::new(Mutex::new(None));
    let recorded_id = Arc::clone(&seen_id);
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        patch(
            move |Path(workspace_id): Path<String>, Json(body): Json<serde_json::Value>| {
                let recorded = Arc::clone(&recorded);
                let recorded_id = Arc::clone(&recorded_id);
                async move {
                    *recorded.lock().expect("body lock") = Some(body);
                    *recorded_id.lock().expect("id lock") = Some(workspace_id);
                    Json(serde_json::json!({"id": "workspace/main", "name": "Renamed"}))
                }
            },
        ),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .patch(format!(
            "http://{registry_address}/api/v1/workspaces/workspace%2Fmain"
        ))
        .bearer_auth("caller-token")
        .json(&serde_json::json!({"name": "Renamed"}))
        .send()
        .await
        .expect("workspace update response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(
        received.lock().expect("body lock").take(),
        Some(serde_json::json!({"name": "Renamed"}))
    );
    assert_eq!(
        seen_id.lock().expect("id lock").take(),
        Some("workspace/main".to_string())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn archive_workspace_proxies_the_auth_service_archive_action() {
    let seen_id = Arc::new(Mutex::new(None));
    let recorded_id = Arc::clone(&seen_id);
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}/archive",
        post(move |Path(workspace_id): Path<String>| {
            let recorded_id = Arc::clone(&recorded_id);
            async move {
                *recorded_id.lock().expect("id lock") = Some(workspace_id);
                Json(serde_json::json!({"id": "workspace-old", "archived": true}))
            }
        }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .post(format!(
            "http://{registry_address}/api/v1/workspaces/workspace-old/archive"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace archive response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(
        seen_id.lock().expect("id lock").take(),
        Some("workspace-old".to_string())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn archive_workspace_surfaces_the_last_active_workspace_conflict() {
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}/archive",
        post(|| async {
            (
                axum::http::StatusCode::CONFLICT,
                "the caller would have no active workspace remaining",
            )
        }),
    ))
    .await;
    let registry_address = spawn_registry(auth_address).await;

    let response = reqwest::Client::new()
        .post(format!(
            "http://{registry_address}/api/v1/workspaces/only-workspace/archive"
        ))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace archive response");

    assert_eq!(response.status(), reqwest::StatusCode::CONFLICT);
    let body = response
        .json::<serde_json::Value>()
        .await
        .expect("conflict JSON");
    assert!(
        body["error"]
            .as_str()
            .expect("conflict message")
            .contains("no active workspace remaining"),
        "conflict detail should reach the caller, got {body}"
    );
}
