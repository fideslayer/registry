use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer as _};

use super::{logs, metrics};

use super::guard::TelemetryGuard;

/// Initializes structured logs and optional OTLP trace and log export.
///
/// # Errors
///
/// Returns an error when exporter or subscriber initialization fails.
pub fn init(service_name: &'static str) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    install_trace_context_propagator();
    if otlp_enabled() {
        init_otlp_subscriber(service_name, filter)
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().with_target(false))
            .try_init()?;
        Ok(TelemetryGuard {
            provider: None,
            logger: None,
            meter: None,
        })
    }
}

/// Installs the W3C trace-context propagator that reads inbound `traceparent` headers.
///
/// Tests call this same function so they run with the production propagator.
pub(crate) fn install_trace_context_propagator() {
    global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());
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
    let logger = logs::logger_provider(resource.clone())?;
    let meter = metrics::enabled()
        .then(|| metrics::meter_provider(resource.clone()))
        .transpose()?;
    if let Some(meter) = &meter {
        global::set_meter_provider(meter.clone());
    }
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
        .with(OpenTelemetryTracingBridge::new(&logger).with_filter(logs::bridge_filter()))
        .try_init()?;
    Ok(TelemetryGuard {
        provider: Some(provider),
        logger: Some(logger),
        meter,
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
