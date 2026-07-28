use chrono::Utc;
use serde_json::Value;

use super::{agent_policy, Flow, Run};

/// Startup task operation for the product API server.
pub(crate) fn startup_task(flow: &Flow, run: &Run) -> Value {
    let policy = agent_policy(flow, run);
    serde_json::json!({
        "prompt": flow.goal,
        "target_url": flow.target_url,
        "auth_hint": flow.auth_hint,
        "success_hint": flow.success_hint,
        "report_template": flow.report_template,
        "agent_policy": policy,
        "flow_id": flow.id,
        "flow_name": flow.name,
        "run_id": run.id,
        "artifacts_dir": "/artifacts",
        "trace_context": adapter_trace_context(flow, run)
    })
}

/// Adapter trace context operation for the product API server.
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
