use super::*;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use std::sync::Arc;
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use crate::modules::api::routes::router::build_router;

/// The production router, composed exactly as `main.rs` composes it.
fn production_router() -> axum::Router {
    let root = std::env::temp_dir().join(format!("fideslayer-request-span-{}", std::process::id()));
    let settings = workspaces_proxy_test_settings(root.join("artifacts"), String::new());
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    build_router(state)
}

/// Sends one request through `router` and returns its exported `request` span.
async fn exported_production_span(
    router: axum::Router,
    request: axum::http::Request<axum::body::Body>,
) -> SpanData {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Scoped to this thread: the oneshot future runs on the test thread.
    let _guard = tracing::subscriber::set_default(subscriber);
    let response = router.oneshot(request).await.expect("response");
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    provider.force_flush().expect("flush spans");
    let spans = exporter.get_finished_spans().expect("finished spans");
    spans
        .into_iter()
        .find(|span| span.name == "request")
        .expect("request span")
}

fn string_attribute(span: &SpanData, key: &str) -> Option<String> {
    let attribute = span.attributes.iter().find(|kv| kv.key.as_str() == key);
    attribute.map(|kv| kv.value.to_string())
}

#[tokio::test(flavor = "multi_thread")]
async fn health_request_exports_a_request_span_with_method_and_uri() {
    let request = axum::http::Request::get("/health").body(axum::body::Body::empty());
    let span = exported_production_span(production_router(), request.expect("request")).await;
    assert_eq!(string_attribute(&span, "method").as_deref(), Some("GET"));
    assert_eq!(string_attribute(&span, "uri").as_deref(), Some("/health"));
    // http.route is only set when the router's MatchedPath reaches the span, so it proves build_router wiring.
    assert_eq!(
        string_attribute(&span, "http.route").as_deref(),
        Some("/health")
    );
    // Compare the typed value: a string 200 would pass a text check but is not the i64 the exporter needs.
    let status = span
        .attributes
        .iter()
        .find(|kv| kv.key.as_str() == "http.response.status_code")
        .map(|kv| kv.value.clone());
    assert_eq!(status, Some(opentelemetry::Value::I64(200)));
}

/// The trace layer wraps the whole production router: every composed route exports its span.
#[tokio::test(flavor = "multi_thread")]
async fn every_production_route_exports_a_request_span_with_its_route() {
    let router = production_router();
    for path in ["/health", "/api-docs/openapi.json", "/swagger-ui"] {
        let request = axum::http::Request::get(path).body(axum::body::Body::empty());
        let span = exported_production_span(router.clone(), request.expect("request")).await;
        let route = string_attribute(&span, "http.route");
        assert_eq!(
            route.as_deref(),
            Some(path),
            "route {path} has no request span"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn incoming_traceparent_becomes_the_parent_of_the_request_span() {
    // Production installs this propagator in telemetry::otlp::init; the test makes the same call.
    crate::telemetry::otlp::install_trace_context_propagator();
    let request = axum::http::Request::get("/health")
        .header(
            "traceparent",
            "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
        )
        .body(axum::body::Body::empty());
    let span = exported_production_span(production_router(), request.expect("request")).await;
    assert_eq!(
        span.span_context.trace_id().to_string(),
        "0af7651916cd43dd8448eb211c80319c"
    );
    assert_eq!(span.parent_span_id.to_string(), "b7ad6b7169203331");
}
