use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use opentelemetry::{
    trace::{Status, TracerProvider as _},
    Value,
};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use super::trace_layer;

/// Sends one request through the Registry trace layer and returns its exported span.
async fn exported_request_span(path: &str) -> SpanData {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Thread-scoped: the current-thread test runtime polls the request on this thread.
    let _guard = tracing::subscriber::set_default(subscriber);
    let router = Router::new()
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/missing", get(|| async { StatusCode::NOT_FOUND }))
        .route("/fail", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
        .layer(trace_layer());
    let request = Request::get(path).body(Body::empty()).expect("request");
    let response = router.oneshot(request).await.expect("response");
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    provider.force_flush().expect("flush spans");
    exporter
        .get_finished_spans()
        .expect("finished spans")
        .into_iter()
        .find(|span| span.name == "request")
        .expect("request span")
}

fn attribute_value(span: &SpanData, key: &str) -> Option<Value> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.clone())
}

/// The status code must be an integer so `TraceQL` can compare it numerically.
fn status_code(span: &SpanData) -> Option<Value> {
    attribute_value(span, "http.response.status_code")
}

#[tokio::test]
async fn server_error_exports_an_error_span_with_the_status_code() {
    let span = exported_request_span("/fail").await;
    assert_eq!(span.status, Status::error(""));
    assert_eq!(status_code(&span), Some(Value::I64(500)));
    assert_eq!(
        attribute_value(&span, "http.route"),
        Some(Value::from("/fail"))
    );
}

#[tokio::test]
async fn success_leaves_the_span_status_unset() {
    let span = exported_request_span("/ok").await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(status_code(&span), Some(Value::I64(200)));
}

#[tokio::test]
async fn client_error_is_not_a_span_error() {
    let span = exported_request_span("/missing").await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(status_code(&span), Some(Value::I64(404)));
}
