use axum::http::{HeaderMap, StatusCode};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tracing_subscriber::layer::SubscriberExt;

use super::receive;

/// Answers one unsigned delivery and returns its status and exported span.
fn unsigned_delivery_span() -> (StatusCode, SpanData) {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    let mut headers = HeaderMap::new();
    headers.insert("x-github-delivery", "delivery-1".parse().expect("header"));
    let status = tracing::subscriber::with_default(subscriber, || {
        receive(Some("secret"), &headers, b"{}", |_, _| {}).status()
    });
    provider.force_flush().expect("flush spans");
    let span = exporter
        .get_finished_spans()
        .expect("finished spans")
        .into_iter()
        .find(|span| span.name == "github_webhook_check")
        .expect("webhook span");
    (status, span)
}

fn attribute(span: &SpanData, key: &str) -> Option<String> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.to_string())
}

#[test]
fn webhook_span_carries_the_http_route_method_and_status() {
    let (status, span) = unsigned_delivery_span();
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        attribute(&span, "http.route").as_deref(),
        Some("/github/webhook")
    );
    assert_eq!(
        attribute(&span, "http.request.method").as_deref(),
        Some("POST")
    );
    assert_eq!(
        attribute(&span, "http.response.status_code").as_deref(),
        Some("401")
    );
    assert_eq!(attribute(&span, "delivery").as_deref(), Some("delivery-1"));
}
