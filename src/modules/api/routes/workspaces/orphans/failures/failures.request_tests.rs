use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use serde_json::Value;

/// Checks the JSON error body that every refusal of this route has, and returns its text.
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
async fn a_body_over_64_kb_is_a_413_with_a_message_and_a_trace_id() {
    let stack = harness().await;
    stack.add("ws-gone-big");
    let big = format!(
        r#"{{"dry_run": false, "workspace_ids": ["{}"]}}"#,
        "x".repeat(70_000)
    );
    let (status, body) = stack.call(Some(KEY), Some(&big)).await;
    let text = message(&body);
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(
        text.contains("65536") && text.contains("Nothing was deleted"),
        "{text}"
    );
    assert_eq!(stack.rows("ws-gone-big"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn another_method_is_a_405_with_a_message_and_a_trace_id() {
    let stack = harness().await;
    let url = format!("{}/admin/orphaned-workspaces", stack.base);
    let keyless = reqwest::Client::new().get(&url).send().await.unwrap();
    assert_eq!(keyless.status(), StatusCode::UNAUTHORIZED, "no key, no 405");
    let response = reqwest::Client::new()
        .get(url)
        .header("x-mcp-api-key", KEY)
        .send()
        .await
        .unwrap();
    let status = response.status();
    assert_eq!(
        response
            .headers()
            .get("allow")
            .and_then(|value| value.to_str().ok()),
        Some("POST")
    );
    let text = message(&response.json::<Value>().await.unwrap());
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(text.contains("POST only"), "{text}");
}

#[tokio::test(flavor = "multi_thread")]
async fn naming_more_than_100_workspaces_is_a_400_and_a_long_refusal_list_is_cut() {
    let stack = harness().await;
    stack.add("ws-gone-cap");
    let ids: Vec<String> = (0..101)
        .map(|index| format!("ws-gone-{index:03}"))
        .collect();
    let body = serde_json::json!({"dry_run": false, "workspace_ids": ids}).to_string();
    let (status, answer) = stack.call(Some(KEY), Some(&body)).await;
    let text = message(&answer);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        text.contains("at most 100") && text.contains("Nothing was deleted"),
        "{text}"
    );
    let live: Vec<String> = (0..30).map(|index| format!("ws-live-{index:02}")).collect();
    let body = serde_json::json!({"dry_run": false, "workspace_ids": live}).to_string();
    let (status, answer) = stack.call(Some(KEY), Some(&body)).await;
    let text = message(&answer);
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        text.contains("and 10 more") && !text.contains("ws-live-29"),
        "{text}"
    );
}
