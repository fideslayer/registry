use serde::Deserialize;

use super::ReviewDecision;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Review request data used by the product API server.
pub struct ReviewRequest {
    /// Decision value for this API data type.
    pub(crate) decision: ReviewDecision,
    /// Note value for this API data type.
    pub(crate) note: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Start run request data used by the product API server.
pub struct StartRunRequest {
    /// Optional deployment environment selected for this run (for example,
    /// development, staging, or production). This chooses the application
    /// target under test; it does not select the agent execution layer.
    pub(crate) environment_key: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Explicit request to execute a previously created Run.
pub struct ExecuteRunRequest {
    /// Handling selected after the deployment environment and Run have already
    /// been chosen. `local_agent` hands the Run to the user's own agent without
    /// launching a FidesLayer runtime. `remote` is reserved for FidesLayer's
    /// managed runtime and is currently unavailable.
    pub(crate) execution_target: super::RunExecutionTarget,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Stop request data used by the product API server.
pub struct StopRequest {}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request to create a Run for a persisted Flow.
pub struct CreateRunRequest {
    /// Flow identifier that owns the new Run.
    pub(crate) flow_id: String,
    /// Optional deployment environment identity (for example, development,
    /// staging, or production) for the application under test. It is distinct
    /// from the agent execution layer selected when this Ready Run is executed.
    pub(crate) environment_key: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Editable human-review fields for a persisted Run.
pub struct UpdateRunRequest {
    /// Optional review decision to record.
    pub(crate) review_decision: Option<ReviewDecision>,
    /// Optional human-review note to record or clear.
    pub(crate) review_note: Option<String>,
}
