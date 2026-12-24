//! Counts each failed relayed export and warns when a signal starts to fail.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use opentelemetry::{
    global,
    metrics::{Counter, Meter},
    KeyValue,
};
use opentelemetry_sdk::{
    error::OTelSdkResult,
    trace::{SpanData, SpanExporter},
    Resource,
};

/// An exporter that counts failures and warns on the first one after a success.
#[derive(Debug)]
pub(crate) struct Warned<E> {
    /// The real exporter.
    pub(super) inner: E,
    /// Whether the last export failed.
    failing: AtomicBool,
    /// Failed export calls, by signal.
    failures: Counter<u64>,
}

impl<E> Warned<E> {
    /// Wraps an exporter.
    pub(crate) fn new(inner: E) -> Self {
        Self::with_meter(inner, &global::meter("fideslayer-registry"))
    }

    /// Wraps an exporter that counts on the given meter.
    pub(crate) fn with_meter(inner: E, meter: &Meter) -> Self {
        Self {
            inner,
            failing: AtomicBool::new(false),
            failures: meter.u64_counter("client_telemetry.failed_exports").build(),
        }
    }

    /// Records the outcome of one export.
    pub(super) fn note(&self, signal: &'static str, result: &OTelSdkResult) {
        if let Err(error) = result {
            self.failures.add(1, &[KeyValue::new("signal", signal)]);
            if !self.failing.swap(true, Ordering::Relaxed) {
                tracing::warn!(signal, %error, "browser telemetry export failed");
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
        self.note("spans", &result);
        result
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
}
