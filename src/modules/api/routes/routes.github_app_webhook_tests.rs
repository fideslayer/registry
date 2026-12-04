use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use tower::ServiceExt;

use super::router_with;

const SECRET: &str = "webhook-secret";
const BODY: &str = r#"{"action":"opened"}"#;

fn signed(secret: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("key");
    mac.update(body.as_bytes());
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

async fn post(secret: Option<&'static str>, event: &str, signature: Option<String>) -> StatusCode {
    let mut request = Request::post("/github/webhook").header("x-github-event", event);
    if let Some(signature) = signature {
        request = request.header("x-hub-signature-256", signature);
    }
    let request = request.body(Body::from(BODY)).expect("request");
    router_with::<()>(secret)
        .oneshot(request)
        .await
        .expect("response")
        .status()
}

#[tokio::test]
async fn missing_secret_is_not_found() {
    let status = post(None, "ping", Some(signed(SECRET, BODY))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn bad_signature_is_unauthorized() {
    let status = post(Some(SECRET), "ping", Some(signed("other", BODY))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ping_is_ok() {
    let status = post(Some(SECRET), "ping", Some(signed(SECRET, BODY))).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn other_events_are_accepted() {
    let status = post(Some(SECRET), "push", Some(signed(SECRET, BODY))).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn missing_signature_is_unauthorized() {
    let status = post(Some(SECRET), "ping", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn commit_action_with_no_fields_is_bad_request() {
    let body = r#"{"action":"opened"}"#;
    let request = Request::post("/github/webhook")
        .header("x-github-event", "pull_request")
        .header("x-hub-signature-256", signed(SECRET, body))
        .body(Body::from(body))
        .expect("request");
    let status = router_with::<()>(Some(SECRET))
        .oneshot(request)
        .await
        .expect("response")
        .status();
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
