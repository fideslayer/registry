use std::sync::{Arc, OnceLock};

use opentelemetry_sdk::{
    logs::SdkLoggerProvider, metrics::SdkMeterProvider, trace::SdkTracerProvider,
};

use super::web::WebSink;

/// The one browser telemetry sink of the process, built on first use.
static WEB_SINK: OnceLock<Option<Arc<WebSink>>> = OnceLock::new();

/// The process sink: the relay sends to it and the guard shuts it down.
pub(crate) fn web_sink() -> Option<Arc<WebSink>> {
    WEB_SINK
        .get_or_init(|| WebSink::from_env().map(Arc::new))
        .clone()
}

/// Owns the process-wide providers and flushes pending spans, logs and metrics on drop.
pub struct TelemetryGuard {
    /// Trace provider retained until shutdown so queued spans can flush.
    pub(super) provider: Option<SdkTracerProvider>,
    /// Log provider retained until shutdown so queued logs can flush.
    pub(super) logger: Option<SdkLoggerProvider>,
    /// Meter provider retained until shutdown so the last metrics can flush.
    pub(super) meter: Option<SdkMeterProvider>,
    /// Browser telemetry export, retained until shutdown so queued records can flush.
    pub(super) web: Option<Arc<WebSink>>,
}

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        // First, so a failed export of the last batch still reaches the meter.
        if let Some(web) = self.web.take() {
            web.shutdown();
        }
        if let Some(Err(error)) = self.provider.take().map(|provider| provider.shutdown()) {
            eprintln!("OpenTelemetry shutdown failed: {error}");
        }
        if let Some(Err(error)) = self.logger.take().map(|logger| logger.shutdown()) {
            eprintln!("OpenTelemetry log shutdown failed: {error}");
        }
        if let Some(Err(error)) = self.meter.take().map(|meter| meter.shutdown()) {
            eprintln!("OpenTelemetry metric shutdown failed: {error}");
        }
    }
}
