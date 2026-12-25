//! Proves the GitHub App head lookup sends trace context and exports its span fields and errors.
use opentelemetry::trace::Status;
use opentelemetry::Value;

use super::github_mock::github_app_seen;
use super::head_span_capture::{attribute, traced_lookup};

const HEAD: &str = "fedcba9876543210fedcba9876543210fedcba98";

#[tokio::test]
async fn pr_head_lookup_sends_traceparent_to_github() {
    let (app, seen) = github_app_seen(Some(HEAD)).await;
    let (head, trace_id, span) = traced_lookup(Some(app)).await;
    let span = span.expect("pull_request_head span");
    let seen = seen.lock().unwrap().clone();
    assert_eq!(head.as_deref(), Some(HEAD));
    assert_eq!(seen.len(), 3, "installation, token and pull request calls");
    let prefix = format!("00-{trace_id}-");
    assert!(
        seen.iter().all(|value| value.starts_with(&prefix)),
        "{seen:?}"
    );
    assert_eq!(
        attribute(&span, "repository"),
        Some(Value::from("owner/name"))
    );
    assert_eq!(attribute(&span, "pr_number"), Some(Value::I64(7)));
    assert_eq!(span.status, Status::Unset);
    assert_eq!(
        attribute(&span, "http.request.method"),
        Some(Value::from("GET"))
    );
    assert_eq!(
        attribute(&span, "http.response.status_code"),
        Some(Value::I64(200))
    );
}

#[tokio::test]
async fn failed_pr_head_lookup_marks_its_span_as_error() {
    let (app, _) = github_app_seen(None).await;
    let (head, _, span) = traced_lookup(Some(app)).await;
    let span = span.expect("pull_request_head span");
    assert_eq!(head, None, "no approval carries over");
    assert_eq!(span.status, Status::error("github_error"));
    assert_eq!(
        attribute(&span, "error.type"),
        Some(Value::from("github_error"))
    );
    assert_eq!(attribute(&span, "pr_number"), Some(Value::I64(7)));
    assert_eq!(
        attribute(&span, "repository"),
        Some(Value::from("owner/name"))
    );
    let event = span
        .events
        .iter()
        .find(|event| event.name.contains("lookup failed"))
        .expect("the ERROR log is on the span");
    let pr_number = event
        .attributes
        .iter()
        .find(|kv| kv.key.as_str() == "pr_number");
    assert_eq!(pr_number.map(|kv| kv.value.clone()), Some(Value::I64(7)));
}
