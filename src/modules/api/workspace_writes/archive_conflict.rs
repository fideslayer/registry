use super::super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};
use axum::{routing::post, Router};

#[tokio::test(flavor = "multi_thread")]
async fn archive_workspace_surfaces_the_last_active_workspace_conflict() {
    let auth_address = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}/archive",
        post(|| async {
            (
                axum::http::StatusCode::CONFLICT,
                axum::Json(serde_json::json!({
                    "error": "conflict: the caller would have no active workspace remaining"
                })),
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
