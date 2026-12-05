use opentelemetry_sdk::{
    logs::SdkLoggerProvider, metrics::SdkMeterProvider, trace::SdkTracerProvider,
};

/// Owns the process-wide providers and flushes pending spans, logs and metrics on drop.
pub struct TelemetryGuard {
    /// Trace provider retained until shutdown so queued spans can flush.
    pub(super) provider: Option<SdkTracerProvider>,
    /// Log provider retained until shutdown so queued logs can flush.
    pub(super) logger: Option<SdkLoggerProvider>,
    /// Meter provider retained until shutdown so the last metrics can flush.
    pub(super) meter: Option<SdkMeterProvider>,
}

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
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
