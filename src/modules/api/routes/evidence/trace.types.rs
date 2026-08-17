use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Run timeline event data exposed to QA leads.
pub struct RunTimelineEvent {
    /// Event type value for this API data type.
    pub(crate) event_type: String,
    /// Label value for this API data type.
    pub(crate) label: String,
    /// Occurred at value for this API data type.
    pub(crate) occurred_at: Option<String>,
    /// Source value for this API data type.
    pub(crate) source: String,
    /// Artifact url value for this API data type.
    pub(crate) artifact_url: Option<String>,
    /// Detail value for this API data type.
    pub(crate) detail: Option<String>,
}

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
/// Goal-language run progress state.
pub enum RunProgressState {
    /// Phase completed.
    Complete,
    /// Phase is active now.
    Active,
    /// Phase is waiting on earlier phases.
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

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Local trace capture status states used by the product API server.
pub enum TraceStatus {
    /// Available state for this API enum.
    Available,
    /// Partial state for this API enum.
    Partial,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Remote trace export status states used by the product API server.
pub enum RemoteTraceExportStatus {
    /// Available state for this API enum.
    Available,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Trace correlation status states used by the product API server.
pub enum TraceCorrelationStatus {
    /// Available state for this API enum.
    Available,
    /// Degraded state for this API enum.
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Trace review status shown alongside the Evidence Bundle.
pub struct TraceReviewStatus {
    /// Local trace capture status value for this API data type.
    pub(crate) trace_status: TraceStatus,
    /// Local trace capture reason value for this API data type.
    pub(crate) trace_status_reason: Option<String>,
    /// Remote trace export status value for this API data type.
    pub(crate) remote_trace_export_status: RemoteTraceExportStatus,
    /// Remote trace export reason value for this API data type.
    pub(crate) remote_trace_export_status_reason: Option<String>,
    /// Trace correlation status value for this API data type.
    pub(crate) trace_correlation_status: TraceCorrelationStatus,
    /// Trace correlation reason value for this API data type.
    pub(crate) trace_correlation_status_reason: Option<String>,
    /// Trace id value for this API data type.
    pub(crate) trace_id: Option<String>,
    /// Traceparent value for this API data type.
    pub(crate) traceparent: Option<String>,
    /// Harness job id value for this API data type.
    pub(crate) harness_job_id: Option<String>,
}
