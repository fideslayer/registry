use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_sdk::logs::{InMemoryLogExporter, SdkLoggerProvider};
use tracing_subscriber::{layer::SubscriberExt, Layer as _};

use crate::telemetry::{logs::bridge_filter, web::STDOUT_TARGET};

#[test]
fn a_relayed_error_is_not_exported_again_as_a_registry_log() {
    let exported = InMemoryLogExporter::default();
    let logger = SdkLoggerProvider::builder()
        .with_simple_exporter(exported.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(OpenTelemetryTracingBridge::new(&logger).with_filter(bridge_filter()));

    tracing::subscriber::with_default(subscriber, || {
        tracing::error!(target: STDOUT_TARGET, "relayed");
        tracing::error!("own");
    });

    assert_eq!(exported.get_emitted_logs().expect("logs").len(), 1);
}
