use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    AdapterStatusSnapshot, ParallelismReview, ParentReviewResult, Run, RunComparison,
    RunTimelineEvent, TraceReviewStatus,
};

#[derive(Debug, Serialize, Deserialize)]
/// Evidence data used by the product API server.
pub struct Evidence {
    /// Run value for this API data type.
    pub(crate) run: Run,
    /// Logs value for this API data type.
    pub(crate) logs: Vec<String>,
    /// Artifacts value for this API data type.
    pub(crate) artifacts: Vec<Value>,
    /// Artifact summary value for this API data type.
    pub(crate) artifact_summary: Vec<EvidenceArtifactSummary>,
    /// Review-oriented timeline derived from useful trace and fallback events.
    pub(crate) run_timeline: Vec<RunTimelineEvent>,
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
    pub(crate) langsmith: Option<Value>,
    /// Manager value for this API data type.
    pub(crate) manager: EvidenceManager,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Evidence artifact status data used by the product API server.
pub enum EvidenceArtifactStatus {
    /// Required evidence artifact is present.
    Ready,
    /// Required evidence artifact is not present.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Evidence artifact summary data used by the product API server.
pub struct EvidenceArtifactSummary {
    /// Kind value for this API data type.
    pub(crate) kind: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Status value for this API data type.
    pub(crate) status: EvidenceArtifactStatus,
    /// Url value for this API data type.
    pub(crate) url: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
/// Evidence manager data used by the product API server.
pub struct EvidenceManager {
    /// Current value for this API data type.
    pub(crate) current: Option<Value>,
    /// Last result value for this API data type.
    pub(crate) last_result: Option<Value>,
}
