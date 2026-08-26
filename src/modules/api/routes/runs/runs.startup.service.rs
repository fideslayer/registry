use chrono::Utc;
use serde_json::Value;

use super::{Flow, Run};

/// Adapter trace context operation for the product API server.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
pub(crate) fn adapter_trace_context(flow: &Flow, run: &Run) -> Value {
    serde_json::json!({
        "run_id": run.id,
        "flow_id": flow.id,
        "trace_id": adapter_trace_id(&run.id),
        "traceparent": adapter_traceparent(&run.id),
        "span_audience": "timeline",
        "local_trace_artifact": "/artifacts/full-trace.jsonl"
    })
}

/// Adapter trace id operation for the product API server.
pub(crate) fn adapter_trace_id(run_id: &str) -> String {
    let compact = run_id
        .chars()
        .filter(|character| {
            character.is_ascii_digit() || matches!(character, 'a'..='f' | 'A'..='F')
        })
        .map(|character| character.to_ascii_lowercase())
        .collect::<String>();
    format!("{compact:0<32}").chars().take(32).collect()
}

/// Adapter traceparent operation for the product API server.
pub(crate) fn adapter_traceparent(run_id: &str) -> String {
    format!("00-{}-0000000000000001-01", adapter_trace_id(run_id))
}

/// Now iso operation for the product API server.
pub(crate) fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Empty to none operation for the product API server.
pub(crate) fn empty_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|item| {
        let trimmed = item.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

/// Truncate operation for the product API server.
pub(crate) fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}
