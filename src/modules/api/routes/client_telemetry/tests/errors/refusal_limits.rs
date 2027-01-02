use axum::http::StatusCode;
use serde_json::json;

use super::{
    refusal_tests::refusal,
    support::{span, start},
};

#[tokio::test]
async fn an_oversized_body_gets_the_json_error_with_a_trace_code() {
    let relay = start().await;
    let (status, _, error) = refusal(&relay, "test-token", "x".repeat(16 * 1024 + 1)).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let text = error["error"].as_str().expect("error");
    assert!(text.contains("over 16 KiB"), "{text}");
    assert_ne!(error["trace_id"].as_str().expect("trace id"), "");
}

#[tokio::test]
async fn a_rate_limit_names_the_limit_and_when_to_retry() {
    let relay = start().await;
    let body = json!({"spans": [span()]}).to_string();
    // A new minute can start during the loop, so allow for two windows.
    for _ in 0..61 {
        let response = reqwest::Client::new()
            .post(&relay.url)
            .bearer_auth("test-token")
            .body(body.clone())
            .send()
            .await
            .expect("response");
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            break;
        }
    }
    let (status, retry, error) = refusal(&relay, "test-token", body).await;

    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let seconds = retry.expect("Retry-After");
    assert!((1..=60).contains(&seconds), "{seconds}");
    let text = error["error"].as_str().expect("error");
    assert!(
        text.contains("30 requests per minute for one token"),
        "{text}"
    );
    assert!(
        text.contains(&format!("Retry in {seconds} seconds")),
        "{text}"
    );
}
