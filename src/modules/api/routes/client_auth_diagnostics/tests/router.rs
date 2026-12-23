use axum::http::StatusCode;

use super::router_test_server::start;

#[tokio::test]
async fn route_rejects_bodies_larger_than_one_kib() {
    let (address, server) = start().await;
    let response = reqwest::Client::new()
        .post(format!("http://{address}/client-auth/diagnostics"))
        .header("content-type", "application/json")
        .body("x".repeat(1025))
        .send()
        .await
        .expect("oversized request response");

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    server.abort();
}

#[tokio::test]
async fn route_rejects_credential_bearing_event_with_bad_request() {
    let (address, server) = start().await;
    let response = reqwest::Client::new()
        .post(format!("http://{address}/client-auth/diagnostics"))
        .header("authorization", "Bearer secret")
        .json(&serde_json::json!({"failure":"access_denied","auth0Domain":"tenant.us.auth0.com"}))
        .send()
        .await
        .expect("credential-bearing response");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    server.abort();
}

#[tokio::test]
async fn route_accepts_safe_event_without_credentials() {
    let (address, server) = start().await;
    let response = reqwest::Client::new()
        .post(format!("http://{address}/client-auth/diagnostics"))
        .json(&serde_json::json!({
            "failure": "unauthorized_client",
            "auth0Domain": "tenant.us.auth0.com",
            "httpStatus": 403
        }))
        .send()
        .await
        .expect("safe diagnostic response");

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    server.abort();
}
