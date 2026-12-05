//! Proves the GitHub App head lookup sends the caller's W3C trace context to GitHub
//! and exports its span with the PR fields and, on failure, an error status.
use opentelemetry::trace::{Status, TraceContextExt, TraceId, TracerProvider as _};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::github_mock::github_app_seen;
use crate::modules::api::service::github_app_pull_head::pull_request_head;

const HEAD: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// The lookup result, the traceparent headers GitHub saw, the caller's trace id
/// and the exported `pull_request_head` span.
async fn traced_lookup(
    head: Option<&'static str>,
) -> (Option<String>, Vec<String>, TraceId, SpanData) {
    // The same propagator production installs (telemetry/otlp.rs), so other tests keep production behavior.
    opentelemetry::global::set_text_map_propagator(TraceContextPropagator::new());
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Thread-scoped: the current-thread test runtime polls the lookup on this thread.
    let _guard = tracing::subscriber::set_default(subscriber);
    let (app, seen) = github_app_seen(head).await;
    let span = tracing::info_span!("carry_over");
    let trace_id = span.context().span().span_context().trace_id();
    let client = reqwest::Client::new();
    let result = pull_request_head(&client, Some(app), "owner/name", "123", 7)
        .instrument(span)
        .await;
    provider.force_flush().expect("flush spans");
    let lookup_span = exporter
        .get_finished_spans()
        .expect("finished spans")
        .into_iter()
        .find(|span| span.name == "pull_request_head")
        .expect("pull_request_head span");
    let seen = seen.lock().unwrap().clone();
    (result, seen, trace_id, lookup_span)
}

fn attribute(span: &SpanData, key: &str) -> Option<String> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.to_string())
}

#[tokio::test]
async fn pr_head_lookup_sends_traceparent_to_github() {
    let (head, seen, trace_id, span) = traced_lookup(Some(HEAD)).await;
    assert_eq!(head.as_deref(), Some(HEAD));
    assert_eq!(seen.len(), 3, "installation, token and pull request calls");
    let prefix = format!("00-{trace_id}-");
    assert!(
        seen.iter().all(|value| value.starts_with(&prefix)),
        "{seen:?}"
    );
    assert_eq!(
        attribute(&span, "repository").as_deref(),
        Some("owner/name")
    );
    assert_eq!(attribute(&span, "pr_number").as_deref(), Some("7"));
    assert_eq!(span.status, Status::Unset);
}

#[tokio::test]
async fn failed_pr_head_lookup_marks_its_span_as_error() {
    let (head, _, _, span) = traced_lookup(None).await;
    assert_eq!(head, None, "no approval carries over");
    assert!(
        matches!(&span.status, Status::Error { description } if !description.is_empty()),
        "{:?}",
        span.status
    );
    assert_eq!(attribute(&span, "pr_number").as_deref(), Some("7"));
    assert_eq!(
        attribute(&span, "repository").as_deref(),
        Some("owner/name")
    );
    assert!(
        span.events
            .iter()
            .any(|event| event.name.contains("head lookup failed")),
        "the ERROR log is exported on the span: {:?}",
        span.events
    );
}
