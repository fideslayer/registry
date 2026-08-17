use serde::Deserialize;

use super::ReviewDecision;

#[derive(Debug, Deserialize)]
/// Review request data used by the product API server.
pub struct ReviewRequest {
    /// Decision value for this API data type.
    pub(crate) decision: ReviewDecision,
    /// Note value for this API data type.
    pub(crate) note: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Start run request data used by the product API server.
pub struct StartRunRequest {
    /// Environment identity selected for this run.
    pub(crate) environment_key: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Explicit request to execute a previously created Run.
pub struct ExecuteRunRequest {
    /// Execution configuration selected by the user.
    pub(crate) execution_target: super::RunExecutionTarget,
}

#[derive(Debug, Deserialize)]
/// Stop request data used by the product API server.
pub struct StopRequest {}

#[derive(Debug, Deserialize)]
/// Request to create a Run for a persisted Flow.
pub struct CreateRunRequest {
    /// Flow identifier that owns the new Run.
    pub(crate) flow_id: String,
    /// Optional selected Environment identity.
    pub(crate) environment_key: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Editable human-review fields for a persisted Run.
pub struct UpdateRunRequest {
    /// Optional review decision to record.
    pub(crate) review_decision: Option<ReviewDecision>,
    /// Optional human-review note to record or clear.
    pub(crate) review_note: Option<String>,
}
