use std::time::Duration;

use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Owns the process-wide provider and flushes pending spans on drop.
pub struct TelemetryGuard {
    /// Provider retained until shutdown so queued spans can flush.
    provider: Option<SdkTracerProvider>,
}

#[expect(
    clippy::missing_trait_methods,
    reason = "Drop is intentionally implemented only to flush the telemetry provider."
)]
impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        if let Some(Err(error)) = self.provider.take().map(|provider| provider.shutdown()) {
            eprintln!("OpenTelemetry shutdown failed: {error}");
        }
    }
}

/// Initializes structured logs and optional OTLP tracing.
///
/// # Errors
///
/// Returns an error when exporter or subscriber initialization fails.
pub fn init(service_name: &'static str) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());
    if otlp_enabled() {
        init_otlp_subscriber(service_name, filter)
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().with_target(false))
            .try_init()?;
        Ok(TelemetryGuard { provider: None })
    }
}

/// Configures the OTLP exporter and the tracing subscriber.
fn init_otlp_subscriber(
    service_name: &'static str,
    filter: EnvFilter,
) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let resource = Resource::builder().with_service_name(service_name).build();
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .build()?;
    let provider = SdkTracerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build();
    let tracer = provider.tracer(service_name);
    global::set_tracer_provider(provider.clone());
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .try_init()?;
    Ok(TelemetryGuard {
        provider: Some(provider),
    })
}

/// Returns whether a configured OTLP endpoint enables trace export.
fn otlp_enabled() -> bool {
    otlp_endpoint_configured(
        [
            "OTEL_EXPORTER_OTLP_ENDPOINT",
            "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
        ]
        .into_iter()
        .map(std::env::var_os),
    )
}

/// Returns whether one supplied OTLP endpoint value is non-empty.
pub(crate) fn otlp_endpoint_configured(
    values: impl IntoIterator<Item = Option<std::ffi::OsString>>,
) -> bool {
    values
        .into_iter()
        .any(|value| value.is_some_and(|item| !item.is_empty()))
}
