use axum::{http::StatusCode, routing::post, Router};
use serde_json::Value;

use super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};

/// Sends a request and returns the status and the JSON body.
async fn send(request: reqwest::RequestBuilder) -> (u16, Value) {
    let response = request.send().await.expect("response");
    let status = response.status().as_u16();
    (status, response.json().await.expect("JSON error body"))
}

#[tokio::test(flavor = "multi_thread")]
async fn rejections_outside_api_error_answer_the_same_json() {
    let registry = spawn_registry(spawn_auth_service(Router::new()).await).await;
    let client = reqwest::Client::new();
    let url = format!("http://{registry}/api/v1/client-auth/diagnostics");
    let large = client.post(&url).header("content-type", "application/json");
    let (status, body) = send(large.body("x".repeat(2000))).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (413, Some("payload_too_large"))
    );
    assert!(body["trace_id"].is_string());
    let (status, body) = send(client.get(format!("http://{registry}/nowhere"))).await;
    assert_eq!((status, body["code"].as_str()), (404, Some("not_found")));
}

/// An Auth Service that refuses every Workspace call and answers the key check with `key_check`.
async fn refusing_auth(key_check: StatusCode) -> std::net::SocketAddr {
    spawn_auth_service(
        Router::new()
            .route(
                "/v1/workspaces/{workspace_id}/archive",
                post(|| async { StatusCode::UNAUTHORIZED }),
            )
            .route(
                "/v1/service/workspaces/existence",
                post(move || async move { key_check }),
            ),
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_service_key_is_not_blamed_on_the_caller() {
    for (key_check, code) in [
        (StatusCode::UNAUTHORIZED, "sign_in_unavailable"),
        (StatusCode::BAD_REQUEST, "credential_rejected"),
        (StatusCode::SERVICE_UNAVAILABLE, "sign_in_unavailable"),
    ] {
        let registry = spawn_registry(refusing_auth(key_check).await).await;
        let url = format!("http://{registry}/api/v1/workspaces/w/archive");
        let (status, body) = send(reqwest::Client::new().post(url).bearer_auth("token")).await;
        assert_eq!((status, body["code"].as_str()), (401, Some(code)));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn raw_upstream_text_does_not_reach_the_caller() {
    let auth = spawn_auth_service(Router::new().route(
        "/v1/workspaces/{workspace_id}/archive",
        post(|| async { (StatusCode::CONFLICT, "<html>proxy at 10.0.0.1</html>") }),
    ))
    .await;
    let registry = spawn_registry(auth).await;
    let url = format!("http://{registry}/api/v1/workspaces/w/archive");
    let (status, body) = send(reqwest::Client::new().post(url).bearer_auth("token")).await;
    assert_eq!(status, 409);
    assert!(!body["error"].as_str().expect("error").contains("10.0.0.1"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bad_link_and_an_unset_secret_are_named_truly() {
    let registry = spawn_registry(spawn_auth_service(Router::new()).await).await;
    let client = reqwest::Client::new();
    let link = format!("http://{registry}/api/v1/workspaces/w/artifacts/a?exp=1&sig=00");
    let (status, body) = send(client.get(link)).await;
    assert_eq!((status, body["code"].as_str()), (403, Some("link_invalid")));
    let export = format!("http://{registry}/api/v1/workspaces/w/export");
    let (status, body) = send(client.get(export).header("x-mcp-api-key", "key")).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (401, Some("sign_in_unavailable"))
    );
}
