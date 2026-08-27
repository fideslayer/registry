/// String field operation for the product API server.
fn string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// String array field operation for the product API server.
fn string_array_field(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter(|item| !item.trim().is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Adapter health operation for the product API server.
fn adapter_health(value: Option<&Value>) -> AdapterHealth {
    match value.and_then(Value::as_str) {
        Some("available") => AdapterHealth::Available,
        Some("degraded") => AdapterHealth::Degraded,
        Some("not_applicable") => AdapterHealth::NotApplicable,
        _ => AdapterHealth::Unavailable,
    }
}

/// Adapter job status operation for the product API server.
fn adapter_job_status(value: Option<&Value>) -> AdapterJobStatus {
    match value.and_then(Value::as_str) {
        Some("pending") => AdapterJobStatus::Pending,
        Some("running") => AdapterJobStatus::Running,
        Some("complete") => AdapterJobStatus::Complete,
        Some("failed") => AdapterJobStatus::Failed,
        Some("timed_out") => AdapterJobStatus::TimedOut,
        Some("not_applicable") => AdapterJobStatus::NotApplicable,
        _ => AdapterJobStatus::Unknown,
    }
}

/// Adapter artifact status operation for the product API server.
fn adapter_artifact_status(value: Option<&Value>) -> AdapterArtifactStatus {
    match value.and_then(Value::as_str) {
        Some("available" | "uploaded" | "complete") => AdapterArtifactStatus::Available,
        Some("degraded") => AdapterArtifactStatus::Degraded,
        Some("not_applicable") => AdapterArtifactStatus::NotApplicable,
        _ => AdapterArtifactStatus::Missing,
    }
}
