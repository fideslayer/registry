use crate::modules::api::service::{
    AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot, StoredRun,
};

use super::evidence_adapter_status::docker_artifact_status;

/// Builds adapter status for a legacy container-runtime snapshot.
pub(super) fn legacy_adapter_status_snapshot(stored: &StoredRun) -> AdapterStatusSnapshot {
    AdapterStatusSnapshot {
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
    }
}
