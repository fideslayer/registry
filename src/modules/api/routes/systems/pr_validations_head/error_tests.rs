//! Proves failed GitHub App head lookups export a bounded `error.type` and log at the right level.
use axum::http::StatusCode;
use opentelemetry::trace::Status;
use opentelemetry::Value;

use crate::modules::api::service::github_app_pull_head::pull_request_head;

use super::github_mock::github_app_failing;
use super::head_span_capture::{attribute, has_event, traced_lookup};

#[tokio::test]
async fn missing_pull_requests_permission_is_an_error() {
    let app = github_app_failing(StatusCode::FORBIDDEN, StatusCode::OK).await;
    let (head, _, span) = traced_lookup(Some(app)).await;
    let span = span.expect("pull_request_head span");
    assert_eq!(head, None, "no approval carries over");
    assert_eq!(
        attribute(&span, "error.type"),
        Some(Value::from("permission_missing"))
    );
    assert_eq!(span.status, Status::error("permission_missing"));
    assert!(
        has_event(&span, "ERROR", "`pull_requests: read`"),
        "{:?}",
        span.events
    );
}

#[tokio::test]
async fn missing_pull_request_is_not_found() {
    let app = github_app_failing(StatusCode::OK, StatusCode::NOT_FOUND).await;
    let (head, _, span) = traced_lookup(Some(app)).await;
    let span = span.expect("pull_request_head span");
    assert_eq!(head, None, "no approval carries over");
    assert_eq!(
        attribute(&span, "error.type"),
        Some(Value::from("not_found"))
    );
    assert_eq!(span.status, Status::Unset, "a 404 is not a span error");
    assert!(has_event(&span, "WARN", "not found"), "{:?}", span.events);
}

#[tokio::test]
async fn app_off_makes_no_head_span() {
    let (head, _, span) = traced_lookup(None).await;
    assert_eq!(head, None, "no approval carries over");
    assert!(span.is_none(), "{span:?}");
}

/// A GitHub failure is an error, so no caller can read it as "no run".
#[tokio::test]
async fn a_failed_head_read_is_an_error() {
    let app = github_app_failing(StatusCode::OK, StatusCode::BAD_GATEWAY).await;
    let client = reqwest::Client::new();
    let head = pull_request_head(&client, Some(app), "owner/name", "123", 7).await;
    assert!(head.is_err(), "no 'no run' answer after a failure");
}
