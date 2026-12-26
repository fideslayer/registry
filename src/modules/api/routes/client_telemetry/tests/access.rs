use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use serde_json::json;

use super::support::{span, start};

#[tokio::test]
async fn a_request_without_a_token_is_refused_and_not_verified() {
    let relay = start().await;
    let response = reqwest::Client::new()
        .post(&relay.url)
        .json(&json!({"spans": [span()]}))
        .send()
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(relay.verifications.load(Ordering::SeqCst), 0);
    assert_eq!(
        relay.post("wrong", &json!({"spans": [span()]})).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(relay.exported().len(), 0);
}

#[tokio::test]
async fn a_body_over_16_kib_is_refused() {
    let relay = start().await;
    let body = json!({"spans": "x".repeat(16 * 1024)});

    assert_eq!(
        relay.post("test-token", &body).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(relay.verifications.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_cookie_bearing_request_is_refused() {
    let relay = start().await;
    let response = reqwest::Client::new()
        .post(&relay.url)
        .bearer_auth("test-token")
        .header("cookie", "session=1")
        .json(&json!({"spans": [span()]}))
        .send()
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn one_token_is_limited_before_it_is_verified_again() {
    let relay = start().await;
    let body = json!({"spans": [span()]});
    for _ in 0..30 {
        assert_eq!(
            relay.post("test-token", &body).await,
            StatusCode::NO_CONTENT
        );
    }

    assert_eq!(
        relay.post("test-token", &body).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(relay.verifications.load(Ordering::SeqCst), 30);
}

#[tokio::test]
async fn one_user_is_limited_across_tokens() {
    let relay = start().await;
    let body = json!({"spans": [span()]});
    for number in 0..30 {
        let token = format!("test-{number}");
        assert_eq!(relay.post(&token, &body).await, StatusCode::NO_CONTENT);
    }

    assert_eq!(
        relay.post("test-new", &body).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        relay.post("test-other", &body).await,
        StatusCode::NO_CONTENT
    );
}
