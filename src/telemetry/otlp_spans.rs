use std::time::Duration;

use opentelemetry_otlp::{Protocol, WithExportConfig};

/// Builds the OTLP/HTTP span exporter from the operator's OTLP variables.
pub(super) fn span_exporter(
) -> Result<opentelemetry_otlp::SpanExporter, opentelemetry_otlp::ExporterBuildError> {
    opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .build()
}
