use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    AdapterStatusSnapshot, ParallelismReview, ParentReviewResult, Run, RunComparison,
    RunProgressItem, RunTimelineEvent, TraceReviewStatus,
};

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence data used by the product API server.
pub struct Evidence {
    /// Run value for this API data type.
    pub(crate) run: Run,
    /// Logs value for this API data type.
    pub(crate) logs: Vec<String>,
    /// Artifacts value for this API data type.
    #[schema(value_type = Vec<Object>)]
    pub(crate) artifacts: Vec<Value>,
    /// Artifact summary value for this API data type.
    pub(crate) artifact_summary: Vec<EvidenceArtifactSummary>,
    /// Durable artifact manifest with object-store references.
    pub(crate) artifact_manifest: Vec<ArtifactReference>,
    /// Overall artifact persistence status for reviewability.
    pub(crate) artifact_status: EvidenceArtifactStatus,
    /// Review-oriented timeline derived from useful trace and fallback events.
    pub(crate) run_timeline: Vec<RunTimelineEvent>,
    /// Goal-language progress phases for live Run review.
    pub(crate) run_progress: Vec<RunProgressItem>,
    /// Trace availability and correlation status for this run.
    pub(crate) trace: TraceReviewStatus,
    /// Canonical current-vs-baseline comparison for this run.
    pub(crate) comparison: RunComparison,
    /// Parallel child-agent merge status for the parent run.
    pub(crate) parallelism: ParallelismReview,
    /// Compact parent review result merged from comparison and child agents.
    pub(crate) parent_review: ParentReviewResult,
    /// Product-normalized adapter/runtime status snapshot.
    pub(crate) adapter_status: AdapterStatusSnapshot,
    /// Langsmith value for this API data type.
    #[schema(value_type = Object)]
    pub(crate) langsmith: Option<Value>,
    /// Manager value for this API data type.
    pub(crate) manager: EvidenceManager,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Evidence artifact status data used by the product API server.
pub enum EvidenceArtifactStatus {
    /// Required evidence artifact is present.
    Ready,
    /// Optional or debug artifacts are missing or degraded.
    Warning,
    /// Required review evidence is missing.
    Blocked,
    /// Required evidence artifact is not present.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Requirement level for a durable artifact reference.
pub enum ArtifactRequirementLevel {
    /// Artifact is required for a reviewable run.
    Required,
    /// Artifact is required only when the Report cites it or policy asks for it.
    Conditional,
    /// Artifact is useful debug context but not required for reviewability.
    Optional,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Product purpose for a durable artifact reference.
pub enum ArtifactPurpose {
    /// Artifact is part of the review contract.
    Review,
    /// Artifact is debug-only evidence.
    Debug,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Retention state for artifact bytes.
pub enum ArtifactRetentionStatus {
    /// Artifact bytes are retained or expected to be retained.
    Retained,
    /// Artifact metadata exists but bytes were removed by an operator.
    ManuallyRemoved,
    /// Artifact bytes are missing.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Durable artifact metadata exposed in Evidence.
pub struct ArtifactReference {
    /// Product artifact identifier.
    pub(crate) artifact_id: String,
    /// Artifact kind.
    pub(crate) kind: String,
    /// Human-readable artifact label.
    pub(crate) label: String,
    /// Requirement level for reviewability.
    pub(crate) requirement: ArtifactRequirementLevel,
    /// Product purpose.
    pub(crate) purpose: ArtifactPurpose,
    /// Upload/access status.
    pub(crate) status: EvidenceArtifactStatus,
    /// Stable object key, when bytes exist in durable storage.
    pub(crate) object_key: Option<String>,
    /// Content type, when known.
    pub(crate) content_type: Option<String>,
    /// Product-owned artifact URL.
    pub(crate) url: Option<String>,
    /// Retention state.
    pub(crate) retention_status: ArtifactRetentionStatus,
    /// Missing or removed reason.
    pub(crate) reason: Option<String>,
    /// Report fields or findings that cite this artifact.
    pub(crate) cited_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence artifact summary data used by the product API server.
pub struct EvidenceArtifactSummary {
    /// Kind value for this API data type.
    pub(crate) kind: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Status value for this API data type.
    pub(crate) status: EvidenceArtifactStatus,
    /// Requirement level for reviewability.
    pub(crate) requirement: ArtifactRequirementLevel,
    /// Url value for this API data type.
    pub(crate) url: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence manager data used by the product API server.
pub struct EvidenceManager {
    /// Current value for this API data type.
    #[schema(value_type = Object)]
    pub(crate) current: Option<Value>,
    /// Last result value for this API data type.
    #[schema(value_type = Object)]
    pub(crate) last_result: Option<Value>,
}
