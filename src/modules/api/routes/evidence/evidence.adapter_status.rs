use crate::modules::api::service::{
    AdapterArtifactStatus, AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot, StoredRun,
};
use serde_json::Value;

/// Performs the `adapter_status_snapshot` internal operation.
pub(crate) fn adapter_status_snapshot(stored: &StoredRun) -> AdapterStatusSnapshot {
    if is_legacy_container_snapshot(stored) {
        return AdapterStatusSnapshot {
            adapter_status: AdapterHealth::NotApplicable,
            namespace: None,
            job_name: None,
            job_status: AdapterJobStatus::NotApplicable,
            pod_status_summary: None,
            artifact_status: docker_artifact_status(stored),
            last_transition_at: None,
            reason: Some("legacy_runtime_snapshot".to_string()),
            message: Some("Legacy runtime snapshot has no Kubernetes adapter status.".to_string()),
            diagnostic_refs: Vec::new(),
        };
    }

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

/// Returns whether manager state represents a legacy container runtime snapshot.
fn is_legacy_container_snapshot(stored: &StoredRun) -> bool {
    runtime_status(stored).is_some_and(|status| {
        status.get("container_id").is_some()
            || status.get("inspect").is_some()
            || status.get("artifacts").is_some()
            || status.get("exit_code").is_some()
    })
}

/// Returns the best artifact status for a legacy container runtime snapshot.
fn docker_artifact_status(stored: &StoredRun) -> AdapterArtifactStatus {
    runtime_status(stored)
        .and_then(|status| status.get("artifacts"))
        .and_then(Value::as_array)
        .filter(|artifacts| !artifacts.is_empty())
        .map_or(AdapterArtifactStatus::NotApplicable, |_| {
            AdapterArtifactStatus::Available
        })
}

/// Returns current runtime state or completed container result for a run.
fn runtime_status(stored: &StoredRun) -> Option<&Value> {
    stored.manager_current.as_ref().or_else(|| {
        stored
            .manager_last_result
            .as_ref()
            .and_then(|result| result.get("container"))
            .or(stored.manager_last_result.as_ref())
    })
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
