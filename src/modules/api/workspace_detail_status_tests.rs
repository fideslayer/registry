use super::*;
use axum::{routing::get, Router};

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
