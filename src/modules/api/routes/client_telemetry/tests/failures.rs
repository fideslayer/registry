use axum::http::StatusCode;
use opentelemetry::metrics::MeterProvider as _;
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    logs::{InMemoryLogExporter, SdkLoggerProvider},
    metrics::{InMemoryMetricExporter, SdkMeterProvider},
    trace::{SimpleSpanProcessor, SpanData, SpanExporter},
};
use serde_json::json;

use super::support::{span, start_with, Capture};
use crate::telemetry::{
    web::{resource, WebSink},
    Warned,
};

/// An exporter whose endpoint is down.
#[derive(Debug)]
struct Down;

#[expect(
    clippy::missing_trait_methods,
    reason = "the test exporter only fails on export"
)]
impl SpanExporter for Down {
    fn export(
        &self,
        _batch: Vec<SpanData>,
    ) -> impl std::future::Future<Output = OTelSdkResult> + Send {
        std::future::ready(Err(OTelSdkError::InternalFailure(
            "endpoint down".to_string(),
        )))
    }
}

#[tokio::test]
async fn a_failed_export_keeps_the_success_answer_and_warns_once() {
    let logs = SdkLoggerProvider::builder()
        .with_resource(resource())
        .build();
    let sink = WebSink::new(SimpleSpanProcessor::new(Warned::new(Down)), logs);
    let relay = start_with(sink, Capture::default(), InMemoryLogExporter::default()).await;

    for _ in 0..2 {
        let status = relay.post("test-token", &json!({"spans": [span()]})).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let stdout = relay.stdout.text();
    assert_eq!(
        stdout.matches("browser telemetry export failed").count(),
        1,
        "{stdout}"
    );
    assert!(stdout.contains("signal=\"spans\""), "{stdout}");
}

#[tokio::test]
async fn a_failed_export_is_counted_by_signal() {
    let metrics = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder()
        .with_periodic_exporter(metrics.clone())
        .build();
    let exporter = Warned::with_meter(Down, &provider.meter("test"));
    for _ in 0..2 {
        assert!(exporter.export(Vec::new()).await.is_err());
    }
    provider.force_flush().expect("flush");

    let counted = format!("{:?}", metrics.get_finished_metrics().expect("metrics"));
    assert!(
        counted.contains("client_telemetry.failed_exports"),
        "{counted}"
    );
    assert!(counted.contains("spans"), "{counted}");
    assert!(counted.contains("value: 2"), "{counted}");
}

#[test]
fn without_an_operator_endpoint_nothing_is_exported() {
    let unset = [
        "OTEL_EXPORTER_OTLP_ENDPOINT",
        "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
        "OTEL_EXPORTER_OTLP_LOGS_ENDPOINT",
    ];
    temp_env::with_vars_unset(unset, || assert!(WebSink::from_env().is_none()));
}
