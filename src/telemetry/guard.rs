use opentelemetry_sdk::{logs::SdkLoggerProvider, trace::SdkTracerProvider};

/// Owns the process-wide providers and flushes pending spans and logs on drop.
pub struct TelemetryGuard {
    /// Trace provider retained until shutdown so queued spans can flush.
    pub(super) provider: Option<SdkTracerProvider>,
    /// Log provider retained until shutdown so queued logs can flush.
    pub(super) logger: Option<SdkLoggerProvider>,
}

#[expect(
    clippy::missing_trait_methods,
    reason = "Drop is intentionally implemented only to flush the telemetry providers."
)]
impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        if let Some(Err(error)) = self.provider.take().map(|provider| provider.shutdown()) {
            eprintln!("OpenTelemetry shutdown failed: {error}");
        }
        if let Some(Err(error)) = self.logger.take().map(|logger| logger.shutdown()) {
            eprintln!("OpenTelemetry log shutdown failed: {error}");
        }
    }
}
