use axum::{http::StatusCode, response::IntoResponse};
use serde_json::Value;

use super::{super::error_body, answer, ApiError};

/// Runs a bare rejection through the response layer.
async fn rewritten(status: StatusCode, text: &'static str) -> Value {
    let response = error_body((status, text).into_response()).await;
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

#[tokio::test]
async fn not_found_names_the_kind_of_thing() {
    let (status, body) = answer(ApiError::NO_FLOW).await;
    assert_eq!((status, body["code"].as_str()), (404, Some("not_found")));
    assert_eq!(body["resource"], "flow");
    assert!(body["error"].as_str().expect("error").contains("that Flow"));
}

#[tokio::test]
async fn an_unposted_check_says_that_the_record_is_saved() {
    let (status, body) = answer(ApiError::CheckNotUpdated).await;
    assert_eq!(status, 500);
    assert!(body["error"].as_str().expect("error").contains("record is saved"));
}

#[tokio::test]
async fn a_bad_webhook_signature_is_not_a_sign_in() {
    let body = rewritten(StatusCode::UNAUTHORIZED, "").await;
    assert_eq!(body["code"], "signature_rejected");
    assert!(!body["error"].as_str().expect("error").contains("Sign in"));
}

#[tokio::test]
async fn a_rejected_body_still_names_the_field() {
    let body = rewritten(StatusCode::UNPROCESSABLE_ENTITY, "missing field `name`").await;
    let error = body["error"].as_str().expect("error");
    assert!(error.contains("missing field `name`"));
}
