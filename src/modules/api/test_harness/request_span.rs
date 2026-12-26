use super::*;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use std::sync::Arc;
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

#[tokio::test(flavor = "multi_thread")]
async fn health_request_exports_a_request_span_with_method_and_path() {
    let root = std::env::temp_dir().join(format!("fideslayer-request-span-{}", std::process::id()));
    let settings = workspaces_proxy_test_settings(root.join("artifacts"), String::new());
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let router = crate::modules::api::routes::router::build_router(state);

    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Scoped to this thread: the oneshot future runs on the test thread, no global state.
    let _guard = tracing::subscriber::set_default(subscriber);

    let request = axum::http::Request::get("/health")
        .body(axum::body::Body::empty())
        .expect("request");
    let response = router.oneshot(request).await.expect("response");
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    provider.force_flush().expect("flush spans");

    let spans = exporter.get_finished_spans().expect("finished spans");
    let span = spans
        .iter()
        .find(|span| span.name == "request")
        .expect("request span");
    let attribute = |key: &str| {
        span.attributes
            .iter()
            .find(|kv| kv.key.as_str() == key)
            .map(|kv| kv.value.to_string())
    };
    assert_eq!(attribute("http.request.method").as_deref(), Some("GET"));
    assert_eq!(attribute("url.path").as_deref(), Some("/health"));
    // http.route is only set when the router's MatchedPath reaches the span, so it proves build_router wiring.
    assert_eq!(attribute("http.route").as_deref(), Some("/health"));
    // Compare the typed value: a string 200 would pass a text check but is not the i64 the exporter needs.
    let status = span
        .attributes
        .iter()
        .find(|kv| kv.key.as_str() == "http.response.status_code")
        .map(|kv| kv.value.clone());
    assert_eq!(status, Some(opentelemetry::Value::I64(200)));
}
