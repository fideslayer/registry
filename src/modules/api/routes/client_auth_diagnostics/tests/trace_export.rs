use opentelemetry::trace::TracerProvider as _;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_sdk::{
    logs::{InMemoryLogExporter, SdkLoggerProvider},
    trace::SdkTracerProvider,
};
use tracing::instrument::WithSubscriber;
use tracing_subscriber::layer::SubscriberExt;

#[tokio::test]
async fn the_anonymous_diagnostic_is_exported_with_a_trace_id() {
    let exported = InMemoryLogExporter::default();
    let logger = SdkLoggerProvider::builder()
        .with_simple_exporter(exported.clone())
        .build();
    let tracer = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(tracer.tracer("test")))
        .with(OpenTelemetryTracingBridge::new(&logger));
    let dispatch = tracing::Dispatch::new(subscriber);
    let app = super::router()
        .layer(crate::telemetry::trace_layer())
        .layer(axum::middleware::from_fn(
            move |request: axum::extract::Request, next: axum::middleware::Next| {
                next.run(request).with_subscriber(dispatch.clone())
            },
        ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("server") });

    reqwest::Client::new()
        .post(format!("http://{address}/client-auth/diagnostics"))
        .json(&serde_json::json!({"failure":"access_denied","auth0Domain":"tenant.us.auth0.com"}))
        .send()
        .await
        .expect("response");

    let records = exported.get_emitted_logs().expect("logs");
    let event = records
        .iter()
        .find(|item| format!("{:?}", item.record).contains("client_auth_diagnostic"))
        .expect("diagnostic record");
    assert!(event.record.trace_context().is_some());
}
