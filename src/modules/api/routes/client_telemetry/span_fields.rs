use std::time::{Duration, SystemTime, UNIX_EPOCH};

use opentelemetry::KeyValue;

use super::super::contracts::{ClientSpan, SpanAttributes};

/// Oldest accepted start time, before now.
const MAX_AGE: Duration = Duration::from_secs(3_600);
/// Furthest accepted start time, after now.
const MAX_SKEW: Duration = Duration::from_secs(300);

/// Start and end time; a start outside the accepted window becomes now.
pub(super) fn times(span: &ClientSpan) -> (SystemTime, SystemTime) {
    let now = SystemTime::now();
    let start = UNIX_EPOCH
        .checked_add(Duration::from_millis(span.start_time_unix_ms))
        .filter(|start| *start >= now - MAX_AGE && *start <= now + MAX_SKEW)
        .unwrap_or(now);
    (start, start + Duration::from_millis(span.duration_ms.into()))
}

/// The accepted attributes plus the browser's own trace id.
pub(super) fn attributes(input: &SpanAttributes, client_trace_id: String) -> Vec<KeyValue> {
    let mut out = vec![KeyValue::new("client.trace_id", client_trace_id)];
    let texts = [("http.request.method", &input.method), ("http.route", &input.route)];
    out.extend(
        texts
            .into_iter()
            .filter_map(|(key, value)| value.clone().map(|text| KeyValue::new(key, text))),
    );
    let ids = [
        ("runId", input.run_id),
        ("threadId", input.thread_id),
        ("previousThreadId", input.previous_thread_id),
    ];
    out.extend(
        ids.into_iter()
            .filter_map(|(key, value)| value.map(|id| KeyValue::new(key, id.to_string()))),
    );
    let numbers = [
        ("http.response.status_code", input.status.map(u32::from)),
        ("duration_ms", input.duration_ms),
        ("message_count", input.message_count),
        ("expected_count", input.expected_count),
        ("previous_count", input.previous_count),
        ("content_count", input.content_count),
    ];
    out.extend(
        numbers
            .into_iter()
            .filter_map(|(key, value)| value.map(|number| KeyValue::new(key, i64::from(number)))),
    );
    out
}
