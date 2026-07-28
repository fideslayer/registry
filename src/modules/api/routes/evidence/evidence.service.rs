use super::{
    AdapterArtifactStatus, AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot, StoredRun, Value,
};

/// Adapter status snapshot operation for the product API server.
pub(crate) fn adapter_status_snapshot(stored: &StoredRun) -> AdapterStatusSnapshot {
    let kubernetes = stored
        .manager_current
        .as_ref()
        .and_then(|value| value.get("kubernetes"))
        .or_else(|| {
            stored
                .manager_last_result
                .as_ref()
                .and_then(|value| value.get("kubernetes"))
        });
    let Some(kubernetes) = kubernetes else {
        return AdapterStatusSnapshot {
            adapter_status: AdapterHealth::Unavailable,
            namespace: None,
            job_name: None,
            job_status: AdapterJobStatus::Unknown,
            pod_status_summary: None,
            artifact_status: AdapterArtifactStatus::Missing,
            last_transition_at: None,
            reason: Some("kubernetes_status_unavailable".to_string()),
            message: None,
            diagnostic_refs: Vec::new(),
        };
    };

    AdapterStatusSnapshot {
        adapter_status: adapter_health(kubernetes.get("adapter_status")),
        namespace: string_field(kubernetes, "namespace"),
        job_name: string_field(kubernetes, "job_name"),
        job_status: adapter_job_status(kubernetes.get("job_status")),
        pod_status_summary: string_field(kubernetes, "pod_status_summary"),
        artifact_status: adapter_artifact_status(kubernetes.get("artifact_status")),
        last_transition_at: string_field(kubernetes, "last_transition_at"),
        reason: string_field(kubernetes, "reason"),
        message: string_field(kubernetes, "message"),
        diagnostic_refs: string_array_field(kubernetes, "diagnostic_refs"),
    }
}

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
        _ => AdapterJobStatus::Unknown,
    }
}

/// Adapter artifact status operation for the product API server.
fn adapter_artifact_status(value: Option<&Value>) -> AdapterArtifactStatus {
    match value.and_then(Value::as_str) {
        Some("available" | "uploaded" | "complete") => AdapterArtifactStatus::Available,
        Some("degraded") => AdapterArtifactStatus::Degraded,
        _ => AdapterArtifactStatus::Missing,
    }
}
