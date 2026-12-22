//! Logs one warning when a relayed export starts to fail.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use opentelemetry_sdk::{
    error::OTelSdkResult,
    logs::{LogBatch, LogExporter},
    trace::{SpanData, SpanExporter},
    Resource,
};

/// An exporter that warns on the first failure after a success.
#[derive(Debug)]
pub(crate) struct Warned<E> {
    /// The real exporter.
    inner: E,
    /// Whether the last export failed.
    failing: AtomicBool,
}

impl<E> Warned<E> {
    /// Wraps an exporter.
    pub(crate) const fn new(inner: E) -> Self {
        Self {
            inner,
            failing: AtomicBool::new(false),
        }
    }

    /// Records the outcome of one export.
    fn note(&self, result: &OTelSdkResult) {
        if let Err(error) = result {
            if !self.failing.swap(true, Ordering::Relaxed) {
                tracing::warn!(%error, "browser telemetry export failed");
            }
        } else {
            self.failing.store(false, Ordering::Relaxed);
        }
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "only export and the two methods that delegate are needed"
)]
impl<E: SpanExporter> SpanExporter for Warned<E> {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        let result = self.inner.export(batch).await;
        self.note(&result);
        result
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "only export and the two methods that delegate are needed"
)]
impl<E: LogExporter> LogExporter for Warned<E> {
    async fn export(&self, batch: LogBatch<'_>) -> OTelSdkResult {
        let result = self.inner.export(batch).await;
        self.note(&result);
        result
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
}
