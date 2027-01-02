use opentelemetry_sdk::logs::{InMemoryLogExporter, SdkLoggerProvider};
use serde_json::{json, Value};

use super::support::Capture;
use crate::telemetry::web::{resource, WebSink};

/// A valid failed span.
pub(super) fn span() -> Value {
    json!({
        "traceId": "0123456789abcdef0123456789abcdef", "spanId": "0123456789abcdef",
        "parentSpanId": "fedcba9876543210", "name": "GET",
        "startTimeUnixMs": 1, "durationMs": 5,
        "attributes": {"http.request.method": "GET", "http.response.status_code": 500,
            "http.route": "/api/v1/runs/{run_id}"},
        "error": {"code": "http_error", "type": "TypeError"}
    })
}

/// An in-memory sink with its readers.
pub(super) fn memory_sink() -> (WebSink, Capture, InMemoryLogExporter) {
    let spans = Capture::default();
    let logs = InMemoryLogExporter::default();
    let provider = SdkLoggerProvider::builder()
        .with_resource(resource())
        .with_simple_exporter(logs.clone())
        .build();
    (WebSink::new(spans.clone(), provider), spans, logs)
}
