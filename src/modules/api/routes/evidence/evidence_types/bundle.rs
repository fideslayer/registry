use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    evidence_types_artifact_reference::ArtifactReference,
    evidence_types_artifact_status::EvidenceArtifactStatus,
    evidence_types_artifact_summary::EvidenceArtifactSummary,
};
use crate::modules::api::run_response::RunActorFields;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::load_plan;
use crate::modules::api::service::{
    AdapterStatusSnapshot, ApiError, AppState, EvidenceManager, ParallelismReview,
    ParentReviewResult, Run, RunComparison, RunPlan, RunProgressItem, RunTimelineEvent,
    TraceReviewStatus,
};

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// The Run of an evidence bundle, with the plan saved for it.
pub struct EvidenceRun {
    /// The Run, flattened so existing clients keep the same fields.
    #[serde(flatten)]
    pub(crate) run: Run,
    /// The saved plan of the Run; omitted until the agent saves one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) plan: Option<RunPlan>,
}

impl EvidenceRun {
    /// Pairs a Run with its saved plan; the caller authorizes the access first.
    pub(crate) fn load(state: &AppState, run: Run) -> Result<Self, ApiError> {
        let plan = state.with_db(|db| load_plan(db, &run.id))?;
        Ok(Self { run, plan })
    }
}

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence data used by the product API server.
pub struct Evidence {
    /// Run value for this API data type, with its saved plan.
    pub(crate) run: EvidenceRun,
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
    /// Who started and reviewed the run.
    #[serde(flatten)]
    pub(crate) actors: RunActorFields,
    /// Manager value for this API data type.
    pub(crate) manager: EvidenceManager,
}
