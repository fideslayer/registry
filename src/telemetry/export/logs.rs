use std::time::Duration;

use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{logs::SdkLoggerProvider, Resource};
use tracing_subscriber::EnvFilter;

/// Excludes the exporter's own HTTP and OpenTelemetry events from log export,
/// so a failing export cannot feed itself,
/// and the relayed browser errors, which the web log export already sends.
pub(super) fn bridge_filter() -> EnvFilter {
    EnvFilter::new(
        "info,opentelemetry=off,opentelemetry_sdk=off,opentelemetry_otlp=off,reqwest=off,hyper=off,hyper_util=off,h2=off,client_telemetry=off",
    )
}

/// Builds a batching OTLP log provider that shares the service resource with traces.
///
/// # Errors
///
/// Returns an error when the OTLP log exporter cannot be built.
pub(super) fn logger_provider(
    resource: Resource,
) -> Result<SdkLoggerProvider, Box<dyn std::error::Error>> {
    let exporter = log_exporter()?;
    Ok(SdkLoggerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build())
}

/// Builds the OTLP/HTTP log exporter from the operator's OTLP variables.
pub(super) fn log_exporter(
) -> Result<opentelemetry_otlp::LogExporter, opentelemetry_otlp::ExporterBuildError> {
    opentelemetry_otlp::LogExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .build()
}
