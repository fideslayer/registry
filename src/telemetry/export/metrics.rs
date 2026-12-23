use std::time::Duration;

use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{metrics::SdkMeterProvider, Resource};

/// Returns whether a general or metrics OTLP endpoint is set, so a traces-only setup does not
/// send metrics to the default localhost endpoint. Checked only after trace export is on
/// (`otlp::init`): a metrics endpoint without a traces endpoint exports nothing.
pub(super) fn enabled() -> bool {
    super::otlp::otlp_endpoint_configured(
        [
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "OTEL_EXPORTER_OTLP_METRICS_ENDPOINT",
        ]
        .into_iter()
        .map(std::env::var_os),
    )
}

/// Builds an OTLP meter provider that exports on a fixed period and shares the service resource.
///
/// # Errors
///
/// Returns an error when the OTLP metric exporter cannot be built.
pub(super) fn meter_provider(
    resource: Resource,
) -> Result<SdkMeterProvider, Box<dyn std::error::Error>> {
    let exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .build()?;
    Ok(SdkMeterProvider::builder()
        .with_resource(resource)
        .with_periodic_exporter(exporter)
        .build())
}
