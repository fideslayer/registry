use super::*;
use axum::{routing::get, Json, Router};
use std::sync::{Arc, Mutex};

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
