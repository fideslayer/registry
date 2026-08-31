use crate::modules::api::service::{AdapterArtifactStatus, AdapterHealth, AdapterJobStatus};
use serde_json::Value;

/// Reads optional textual fields from an adapter-status document.
pub(super) fn string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Reads non-blank textual array fields from an adapter-status document.
pub(super) fn string_array_field(value: &Value, key: &str) -> Vec<String> {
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

/// Interprets the adapter health value recorded by the runtime manager.
pub(super) fn adapter_health(value: Option<&Value>) -> AdapterHealth {
    match value.and_then(Value::as_str) {
        Some("available") => AdapterHealth::Available,
        Some("degraded") => AdapterHealth::Degraded,
        Some("not_applicable") => AdapterHealth::NotApplicable,
        _ => AdapterHealth::Unavailable,
    }
}

/// Interprets the adapter job-status value recorded by the runtime manager.
pub(super) fn adapter_job_status(value: Option<&Value>) -> AdapterJobStatus {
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

/// Interprets the adapter artifact-status value recorded by the runtime manager.
pub(super) fn adapter_artifact_status(value: Option<&Value>) -> AdapterArtifactStatus {
    match value.and_then(Value::as_str) {
        Some("available" | "uploaded" | "complete") => AdapterArtifactStatus::Available,
        Some("degraded") => AdapterArtifactStatus::Degraded,
        Some("not_applicable") => AdapterArtifactStatus::NotApplicable,
        _ => AdapterArtifactStatus::Missing,
    }
}
