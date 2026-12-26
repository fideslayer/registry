use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer as _};

use super::{logs, metrics, otlp_spans::span_exporter};

use super::guard::{web_sink, TelemetryGuard};

/// Initializes structured logs and optional OTLP trace and log export.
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
        Ok(TelemetryGuard {
            provider: None,
            logger: None,
            meter: None,
            web: None,
        })
    }
}

/// Configures the OTLP exporter and the tracing subscriber.
fn init_otlp_subscriber(
    service_name: &'static str,
    filter: EnvFilter,
) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let resource = Resource::builder().with_service_name(service_name).build();
    let exporter = span_exporter()?;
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
        // After the meter provider and subscriber, so the sink can count and warn.
        web: web_sink(),
    })
}

/// Returns whether a configured OTLP endpoint enables trace export.
pub(super) fn otlp_enabled() -> bool {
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
