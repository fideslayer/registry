use std::time::Duration;

use opentelemetry_sdk::{
    logs::SdkLoggerProvider, metrics::SdkMeterProvider, trace::SdkTracerProvider,
};

use super::flush::{flush_all, Flush};

/// Longest wait for the final flush; part of the platform grace time (see `crate::shutdown`).
const FLUSH_TIMEOUT: Duration = Duration::from_secs(3);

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
        let mut tasks: Vec<Flush> = Vec::new();
        // `force_flush` first: batch `shutdown` does not report a failed final export.
        if let Some(traces) = self.provider.take() {
            tasks.push((
                "traces",
                Box::new(move || {
                    let flushed = traces.force_flush();
                    let stopped = traces.shutdown();
                    flushed.and(stopped)
                }),
            ));
        }
        if let Some(logs) = self.logger.take() {
            tasks.push((
                "logs",
                Box::new(move || {
                    let flushed = logs.force_flush();
                    let stopped = logs.shutdown();
                    flushed.and(stopped)
                }),
            ));
        }
        if let Some(metrics) = self.meter.take() {
            tasks.push((
                "metrics",
                Box::new(move || {
                    let flushed = metrics.force_flush();
                    let stopped = metrics.shutdown();
                    flushed.and(stopped)
                }),
            ));
        }
        flush_all(tasks, FLUSH_TIMEOUT);
    }
}
