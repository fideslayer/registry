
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
