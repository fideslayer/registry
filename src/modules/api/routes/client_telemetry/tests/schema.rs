use axum::http::StatusCode;
use serde_json::{json, Value};

use super::support::{span, start};

/// The valid span with one value set.
fn with(pointer: &str, key: &str, value: Value) -> Value {
    let mut changed = span();
    changed.pointer_mut(pointer).expect("pointer")[key] = value;
    json!({"spans": [changed]})
}

#[tokio::test]
async fn anything_outside_the_fixed_lists_is_refused() {
    let relay = start().await;
    let bodies = [
        with("", "name", json!("agent.browser.evil")),
        with("", "message", json!("free text")),
        with("", "traceId", json!("0".repeat(32))),
        with("", "spanId", json!("xyz")),
        with("", "parentSpanId", json!("0".repeat(16))),
        with("", "durationMs", json!(3_600_001)),
        with(
            "/attributes",
            "url.full",
            json!("https://example.test/?token=secret"),
        ),
        with("/attributes", "service.name", json!("other")),
        with("/attributes", "http.route", json!("/systems/abc-123")),
        with("/attributes", "http.route", json!("/runs?token=secret")),
        with("/attributes", "http.request.method", json!("BREW")),
        with("/attributes", "http.response.status_code", json!(600)),
        with("/attributes", "runId", json!("user@example.test")),
        with("/error", "code", json!("boom")),
        with("/error", "type", json!("private@example.test")),
        with("/error", "stack", json!("at main")),
        json!({"spans": []}),
        json!({"spans": vec![span(); 33]}),
        json!({"spans": [span()], "deployment.environment": "prod"}),
    ];
    for (number, body) in bodies.iter().enumerate() {
        let token = format!("test-{number}");
        assert_eq!(
            relay.post(&token, body).await,
            StatusCode::BAD_REQUEST,
            "{body}"
        );
    }
    assert_eq!(relay.exported().len(), 0);
}

#[tokio::test]
async fn page_templates_with_a_workspace_prefix_are_accepted() {
    let relay = start().await;
    let mut renamed = span();
    renamed["name"] = json!("browser.request");
    let body = json!({"spans": [renamed]});
    assert_eq!(
        relay.post("test-other", &body).await,
        StatusCode::NO_CONTENT
    );
    for route in [
        "/",
        "/[userId]/workspace/new",
        "/runs/[runId]",
        "/workspaces/[workspaceId]/systems/[systemId]/flow",
    ] {
        let body = with("/attributes", "http.route", json!(route));
        assert_eq!(
            relay.post("test-token", &body).await,
            StatusCode::NO_CONTENT,
            "{route}"
        );
    }
}
