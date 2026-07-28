use serde_json::Value;

use crate::modules::api::service::extract_logs;

/// Describe report operation for the product API server.
pub(crate) fn describe_report(
    current: Option<&Value>,
    last_result: Option<&Value>,
) -> Option<String> {
    if let Some(current) = current {
        return Some(describe_snapshot(current));
    }
    last_result.map(|result| {
        let final_reason = result
            .get("final_reason")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let failure = runtime_failure(result).map(describe_runtime_failure);
        let snapshot = result
            .get("container")
            .map(describe_snapshot)
            .unwrap_or_default();
        let logs = result
            .get("container")
            .and_then(extract_logs)
            .unwrap_or_default()
            .join("\n");
        [
            format!("final reason: {final_reason}"),
            failure.unwrap_or_default(),
            snapshot,
            logs,
        ]
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
    })
}

/// Runtime failure operation for the product API server.
pub(crate) fn runtime_failure(result: &Value) -> Option<&Value> {
    result.get("failure").filter(|value| !value.is_null())
}

/// Describe runtime failure operation for the product API server.
fn describe_runtime_failure(failure: &Value) -> String {
    let reason = failure
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("Agent failed before browser tools ran");
    let category = failure
        .get("category")
        .and_then(Value::as_str)
        .unwrap_or("runtime_failure");
    let trace_reason = failure
        .get("browser_trace_reason")
        .and_then(Value::as_str)
        .unwrap_or("No Playwright trace was produced because the browser flow never ran.");
    let evidence = failure.get("evidence").and_then(Value::as_str);

    [
        format!("failure: {reason}"),
        format!("category: {category}"),
        trace_reason.to_string(),
        evidence
            .map(|value| format!("evidence: {value}"))
            .unwrap_or_default(),
    ]
    .into_iter()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

/// Describe snapshot operation for the product API server.
fn describe_snapshot(snapshot: &Value) -> String {
    let name = snapshot
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let image = snapshot
        .get("image")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let status = snapshot
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let running = snapshot
        .get("running")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let command = snapshot
        .get("command_line")
        .and_then(Value::as_str)
        .unwrap_or("");
    let exit = snapshot
        .get("exit_code")
        .and_then(Value::as_i64)
        .map_or_else(|| "n/a".to_string(), |code| code.to_string());
    [
        format!("container {name} ({image})"),
        format!(
            "status: {status}{}",
            if running { " (running)" } else { "" }
        ),
        format!("command: {command}"),
        format!("exit code: {exit}"),
    ]
    .join("\n")
}
