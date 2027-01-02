use axum::http::{header, StatusCode};
use serde_json::{json, Value};

use super::{
    harness::Harness,
    support::{span, start},
};

/// Posts raw bytes and returns the status, `Retry-After` and the JSON error body.
pub(super) async fn refusal(
    relay: &Harness,
    token: &str,
    body: String,
) -> (StatusCode, Option<u64>, Value) {
    let response = reqwest::Client::new()
        .post(&relay.url)
        .bearer_auth(token)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .expect("response");
    let status = response.status();
    let retry = response
        .headers()
        .get(header::RETRY_AFTER)
        .map(|value| value.to_str().expect("text").parse().expect("seconds"));
    (status, retry, response.json().await.expect("json body"))
}

#[tokio::test]
async fn a_refused_batch_names_the_field_and_rule_without_the_value() {
    let relay = start().await;
    let cases = [
        (
            "name",
            json!("private-name"),
            "spans[0].name is not an accepted span name",
        ),
        (
            "durationMs",
            json!(3_600_001),
            "spans[0].durationMs must be at most 3600000",
        ),
        (
            "durationMs",
            json!("private-text"),
            "spans[0].durationMs has a value of the wrong type",
        ),
        (
            "private-key",
            json!(1),
            "spans[0] has a field that is not in the schema",
        ),
    ];
    for (number, (key, value, expected)) in cases.into_iter().enumerate() {
        let mut changed = span();
        changed[key] = value;
        let body = json!({"spans": [changed]}).to_string();
        let (status, _, error) = refusal(&relay, &format!("test-{number}"), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let text = error["error"].as_str().expect("error");
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("private"), "{text}");
    }
    let (_, _, error) = refusal(&relay, "test-token", "{private".to_string()).await;
    let text = error["error"].as_str().expect("error");
    assert!(text.contains("body is not valid JSON at line 1"), "{text}");
    let stdout = relay.stdout.text();
    assert_eq!(
        stdout.matches("client telemetry batch refused").count(),
        5,
        "{stdout}"
    );
    assert!(!stdout.contains("private"), "{stdout}");
}
