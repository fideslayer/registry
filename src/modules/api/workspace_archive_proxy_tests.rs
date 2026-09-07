use super::super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};
use axum::{
    extract::Path,
    routing::post,
    Json, Router,
};
use std::sync::{Arc, Mutex};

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
