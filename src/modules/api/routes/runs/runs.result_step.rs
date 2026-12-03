use serde::{Deserialize, Serialize};

/// Outcome of one verification step that a local agent reports.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    /// The step passed.
    Passed,
    /// The step failed.
    Failed,
    /// The step was skipped.
    Skipped,
}

/// One verification step result submitted by a local agent for a Run.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunStepResult {
    /// Stable identifier of the step.
    pub(crate) key: String,
    /// Outcome of the step.
    pub(crate) status: StepStatus,
    /// Wall-clock duration of the step in milliseconds.
    pub(crate) duration_ms: Option<u64>,
    /// Free-text note about the step.
    pub(crate) note: Option<String>,
    /// Evidence references that support the step outcome.
    #[serde(default)]
    pub(crate) evidence: Vec<String>,
}
