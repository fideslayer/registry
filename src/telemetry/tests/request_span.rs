use axum::{
    body::Body,
    http::{Request, StatusCode},
    response::Response,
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

use crate::telemetry::trace_layer;

#[expect(clippy::panic, reason = "the panic is what this route exists to test")]
async fn panic_handler() -> StatusCode {
    std::panic::panic_any("handler panic")
}

/// The routes the span tests send requests to: plain statuses, a panic, a broken body, and
/// nested and merged routes, with the same nest and merge shape as `build_router`.
fn test_router() -> Router {
    Router::new()
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/missing", get(|| async { StatusCode::NOT_FOUND }))
        .route("/fail", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
        .route("/panic", get(panic_handler))
        .route(
            "/broken-body",
            get(|| async {
                let chunks = futures_util::stream::iter(vec![
                    Ok::<&'static [u8], std::io::Error>(b"partial"),
                    Err(std::io::Error::other("body stream failed")),
                ]);
                Response::new(Body::from_stream(chunks))
            }),
        )
        .nest(
            "/api/v1",
            Router::new().route("/nested", get(|| async { StatusCode::OK })),
        )
        .merge(Router::new().route("/merged", get(|| async { StatusCode::OK })))
        .layer(trace_layer())
}

/// Sends one request through the Registry trace layer and returns its exported span.
pub(super) async fn exported_request_span(path: &str) -> SpanData {
    exported_request_span_with(Request::get(path)).await
}

/// Same as `exported_request_span`, for a request the caller has already given headers.
pub(super) async fn exported_request_span_with(builder: axum::http::request::Builder) -> SpanData {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Thread-scoped: the current-thread test runtime polls the request on this thread.
    let _guard = tracing::subscriber::set_default(subscriber);
    let request = builder.body(Body::empty()).expect("request");
    let response = test_router().oneshot(request).await.expect("response");
    // The request span ends when the body finishes. Only `/broken-body` may fail this read;
    // `body_stream_error_exports_an_error_span` checks that failure itself.
    if let Err(error) = axum::body::to_bytes(response.into_body(), usize::MAX).await {
        assert!(
            error.to_string().contains("body stream failed"),
            "unexpected body error: {error}"
        );
    }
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
pub(super) fn status_code(span: &SpanData) -> Option<Value> {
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
async fn handler_panic_exports_an_error_span_with_the_500_status() {
    let span = exported_request_span("/panic").await;
    assert_eq!(span.status, Status::error(""));
    assert_eq!(status_code(&span), Some(Value::I64(500)));
}

#[tokio::test]
async fn handler_panic_returns_a_json_error_with_a_trace_code_and_no_payload() {
    let request = Request::get("/panic").body(Body::empty()).expect("request");
    let response = test_router().oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .map(axum::http::HeaderValue::as_bytes),
        Some(&b"application/json"[..])
    );
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json body");
    assert!(body["error"].as_str().is_some_and(|text| !text.is_empty()));
    assert!(body["trace_id"].as_str().is_some_and(|id| !id.is_empty()));
    assert!(!String::from_utf8_lossy(&bytes).contains("handler panic"));
}

#[tokio::test]
async fn body_stream_error_exports_an_error_span() {
    let span = exported_request_span("/broken-body").await;
    assert_eq!(span.status, Status::error(""));
    assert_eq!(status_code(&span), Some(Value::I64(200)));
}

#[tokio::test]
async fn nested_and_merged_routes_record_their_matched_path() {
    let nested = exported_request_span("/api/v1/nested").await;
    assert_eq!(
        attribute_value(&nested, "http.route"),
        Some(Value::from("/api/v1/nested"))
    );
    let merged = exported_request_span("/merged").await;
    assert_eq!(
        attribute_value(&merged, "http.route"),
        Some(Value::from("/merged"))
    );
}
