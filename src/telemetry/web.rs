//! OTLP export of the browser telemetry that the Registry relays.

use opentelemetry_sdk::{
    logs::SdkLoggerProvider,
    trace::{BatchSpanProcessor, SpanData, SpanProcessor},
    Resource,
};

use super::{logs, otlp, otlp_spans, warned::Warned};

/// Tracing target of relayed errors in stdout; the Registry's own log export skips it.
pub(crate) const STDOUT_TARGET: &str = "client_telemetry";

/// Span and log export under the web app's service name.
pub(crate) struct WebSink {
    /// Receives finished spans with the ids the relay chose.
    spans: Box<dyn SpanProcessor>,
    /// Receives error records.
    logs: SdkLoggerProvider,
}

impl WebSink {
    /// Builds the export from the operator's OTLP variables. Without an endpoint there is no
    /// export: this code holds no endpoint and no credential.
    pub(crate) fn from_env() -> Option<Self> {
        if !otlp::otlp_enabled() {
            return None;
        }
        match Self::exporting() {
            Ok(sink) => Some(sink),
            Err(error) => {
                tracing::warn!(%error, "browser telemetry export is off");
                None
            }
        }
    }

    /// Builds the batching exporters, which never block a request.
    fn exporting() -> Result<Self, Box<dyn std::error::Error>> {
        let spans = BatchSpanProcessor::builder(Warned::new(otlp_spans::span_exporter()?)).build();
        let logs = SdkLoggerProvider::builder()
            .with_resource(resource())
            .with_batch_exporter(Warned::new(logs::log_exporter()?))
            .build();
        Ok(Self::new(spans, logs))
    }

    /// Wraps a span processor and a log provider built with [`resource`].
    pub(crate) fn new(mut spans: impl SpanProcessor + 'static, logs: SdkLoggerProvider) -> Self {
        spans.set_resource(&resource());
        Self {
            spans: Box::new(spans),
            logs,
        }
    }

    /// Queues one span.
    pub(crate) fn span(&self, span: SpanData) {
        self.spans.on_end(span);
    }

    /// Flushes and stops both exporters; a dropped span processor loses its queue.
    pub(crate) fn shutdown(&self) {
        if let Err(error) = self.spans.shutdown() {
            eprintln!("browser telemetry span shutdown failed: {error}");
        }
        if let Err(error) = self.logs.shutdown() {
            eprintln!("browser telemetry log shutdown failed: {error}");
        }
    }

    /// The log provider for error records.
    pub(crate) const fn logs(&self) -> &SdkLoggerProvider {
        &self.logs
    }
}

/// The web app's resource. The environment comes from the Registry's own
/// `OTEL_RESOURCE_ATTRIBUTES`; nothing comes from a request. The service name is
/// fixed to `fideslayer-web`, so browser telemetry is kept apart from the Registry's own.
pub(crate) fn resource() -> Resource {
    Resource::builder()
        .with_service_name("fideslayer-web")
        .build()
}
