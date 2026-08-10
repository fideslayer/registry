//! Vendor-neutral OpenTelemetry setup for the Registry.

use std::time::Duration;

use axum::http::{HeaderMap, Request};
use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_http::{HeaderExtractor, HeaderInjector};
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use tracing::{debug, info_span, Span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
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

/// Builds an inbound server span whose parent is the W3C context sent by the caller.
pub(crate) fn request_span<B>(request: &Request<B>) -> Span {
    let span = info_span!(
        "request",
        method = %request.method(),
        uri = %request.uri(),
        version = ?request.version(),
    );
    global::get_text_map_propagator(|propagator| {
        if span
            .set_parent(propagator.extract(&HeaderExtractor(request.headers())))
            .is_err()
        {
            debug!("request span already had an OpenTelemetry parent");
        }
    });
    span
}

/// Adds the current tracing span's W3C context to downstream HTTP headers.
pub(crate) fn inject_current_context(headers: &mut HeaderMap) {
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&Span::current().context(), &mut HeaderInjector(headers));
    });
}

/// Initializes structured logs and optional OTLP tracing.
///
/// OTLP is enabled only when a standard OTLP endpoint variable is configured.
/// The Registry does not depend on a collector vendor or hosted backend.
///
/// # Errors
///
/// Returns an error when the OTLP exporter or process-wide tracing subscriber
/// cannot be initialized.
pub fn init(service_name: &'static str) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let fmt_layer = tracing_subscriber::fmt::layer().with_target(false);
    global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());

    if otlp_enabled() {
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
            .with(fmt_layer)
            .with(tracing_opentelemetry::layer().with_tracer(tracer))
            .try_init()?;
        Ok(TelemetryGuard {
            provider: Some(provider),
        })
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .try_init()?;
        Ok(TelemetryGuard { provider: None })
    }
}

/// Returns whether a standard OTLP traces endpoint was configured.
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

/// Returns whether one of the supplied OTLP endpoint values is non-empty.
fn otlp_endpoint_configured(values: impl IntoIterator<Item = Option<std::ffi::OsString>>) -> bool {
    values
        .into_iter()
        .any(|value| value.is_some_and(|item| !item.is_empty()))
}

#[cfg(test)]
#[path = "telemetry_tests.rs"]
mod tests;
