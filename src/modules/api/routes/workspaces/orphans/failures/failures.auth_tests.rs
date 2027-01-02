use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use serde_json::Value;
use std::sync::atomic::Ordering;

const DELETE: &str = r#"{"dry_run": false}"#;

/// The error text of a response, after checking that it carries a trace code.
fn message(body: &Value) -> String {
    assert!(
        body["trace_id"]
            .as_str()
            .is_some_and(|code| !code.is_empty()),
        "trace_id in {body}"
    );
    body["error"].as_str().expect("error text").to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_or_wrong_key_is_told_to_send_the_service_key_header() {
    let stack = harness().await;
    for key in [None, Some("wrong")] {
        let (status, body) = stack.call(key, Some(DELETE)).await;
        let text = message(&body);
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(text.contains("x-mcp-api-key"), "{text}");
        assert!(!text.to_lowercase().contains("sign in"), "{text}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_auth_service_call_is_a_502_that_names_it_and_deletes_nothing() {
    let stack = harness().await;
    stack.add("ws-gone-fail");
    stack.auth_down.store(true, Ordering::SeqCst);
    let named = r#"{"dry_run": false, "workspace_ids": ["ws-gone-fail"]}"#;
    let (status, body) = stack.call(Some(KEY), Some(named)).await;
    let text = message(&body);
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(
        text.contains("Auth Service") && text.contains("Nothing was deleted"),
        "{text}"
    );
    assert!(
        !text.contains("127.0.0.1") && !text.contains("http"),
        "no internal URL: {text}"
    );
    assert_eq!(stack.rows("ws-gone-fail"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_id_left_unanswered_is_a_409_that_says_nothing_was_deleted() {
    let stack = harness().await;
    stack.add("ws-gone-silent");
    stack.add("ws-silent");
    let named = r#"{"dry_run": false, "workspace_ids": ["ws-gone-silent"]}"#;
    let (status, body) = stack.call(Some(KEY), Some(named)).await;
    let text = message(&body);
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        text.contains("Auth Service") && text.contains("nothing was deleted"),
        "{text}"
    );
    assert_eq!(
        (stack.rows("ws-gone-silent"), stack.rows("ws-silent")),
        (1, 1)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_body_field_is_a_400_with_a_trace_id() {
    let stack = harness().await;
    let (status, body) = stack
        .call(Some(KEY), Some(r#"{"dry_run": false, "extra": 1}"#))
        .await;
    message(&body);
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
