use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Product-normalized adapter/runtime status snapshot.
pub struct AdapterStatusSnapshot {
    /// Product-level adapter health.
    pub(crate) adapter_status: AdapterHealth,
    /// Environment namespace, when available.
    pub(crate) namespace: Option<String>,
    /// Kubernetes Job name for debug/correlation only.
    pub(crate) job_name: Option<String>,
    /// Normalized Job lifecycle status.
    pub(crate) job_status: AdapterJobStatus,
    /// Compact pod/container status summary.
    pub(crate) pod_status_summary: Option<String>,
    /// Run artifact upload status.
    pub(crate) artifact_status: AdapterArtifactStatus,
    /// Last adapter status transition time.
    pub(crate) last_transition_at: Option<String>,
    /// Status reason.
    pub(crate) reason: Option<String>,
    /// Status message.
    pub(crate) message: Option<String>,
    /// Diagnostic log/event artifact references.
    pub(crate) diagnostic_refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Product-level adapter health values.
pub enum AdapterHealth {
    /// Runtime adapter is available.
    Available,
    /// Runtime adapter is reachable but degraded.
    Degraded,
    /// Runtime adapter status is unavailable.
    Unavailable,
    /// Runtime adapter is not part of this run path.
    NotApplicable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Normalized runtime Job status values.
pub enum AdapterJobStatus {
    /// Job is pending.
    Pending,
    /// Job is running.
    Running,
    /// Job completed.
    Complete,
    /// Job failed.
    Failed,
    /// Job timed out.
    TimedOut,
    /// Job state is unknown.
    Unknown,
    /// Job state is not applicable for this runtime.
    NotApplicable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Artifact upload health values.
pub enum AdapterArtifactStatus {
    /// Artifacts are available.
    Available,
    /// Artifact upload is degraded.
    Degraded,
    /// Required artifacts are missing.
    Missing,
    /// Artifact upload state is not applicable for this adapter.
    NotApplicable,
}
