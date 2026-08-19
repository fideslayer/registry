use axum::http::StatusCode;

use super::router;

#[tokio::test]
async fn route_rejects_bodies_larger_than_one_kib() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("listener address");
    let server = tokio::spawn(async move {
        axum::serve(listener, router())
            .await
            .expect("diagnostic router serves");
    });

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
async fn route_accepts_safe_event_without_credentials() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("listener address");
    let server = tokio::spawn(async move {
        axum::serve(listener, router())
            .await
            .expect("diagnostic router serves");
    });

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
