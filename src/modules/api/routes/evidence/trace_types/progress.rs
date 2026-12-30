use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Goal-language run progress phases used by the product API server.
pub enum RunProgressPhase {
    /// Run was created from a selected Flow.
    Queued,
    /// Runtime manager is starting the agent container.
    StartingAgent,
    /// Agent is checking the Flow goal.
    RunningChecks,
    /// Evidence bundle artifacts are being captured.
    CollectingEvidence,
    /// Report is pending or ready for review.
    ReportReady,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Goal-language run progress state. Only a live run has an `active` phase. A `pending`
/// phase of a run that has ended has no record: it did not happen, or nobody recorded it.
pub enum RunProgressState {
    /// Phase completed.
    Complete,
    /// Phase is active now, on a live run only.
    Active,
    /// Phase is waiting on earlier phases, or has no record in a run that has ended.
    Pending,
    /// Phase is blocked by runtime or product failure.
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Goal-language progress phase with proof for the Run detail UI.
pub struct RunProgressItem {
    /// Stable phase key.
    pub(crate) phase: RunProgressPhase,
    /// Human-readable label.
    pub(crate) label: String,
    /// Human-readable detail.
    pub(crate) detail: String,
    /// Current phase state.
    pub(crate) state: RunProgressState,
    /// Optional evidence/proof string.
    pub(crate) proof: Option<String>,
}
