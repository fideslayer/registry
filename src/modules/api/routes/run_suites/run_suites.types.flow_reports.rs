use serde::{Deserialize, Serialize};

use crate::modules::api::service::RunStepResult;

/// Verdict of one Flow in the suite report.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FlowReportVerdict {
    /// The Run finished without a failed step or a blocking decision.
    Passed,
    /// The Run failed, stopped, was blocked, or reported a failed step.
    Failed,
}

/// Result of one Flow in the suite report: what the report list and the Flow page show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct FlowReport {
    /// Flow that this result belongs to.
    pub(crate) flow_id: String,
    /// Flow name; the flow id when the Flow is not loaded.
    pub(crate) flow_name: String,
    /// Run whose report this result summarizes.
    pub(crate) run_id: String,
    /// Passed or failed.
    pub(crate) verdict: FlowReportVerdict,
    /// Steps with status `passed`.
    pub(crate) steps_passed: usize,
    /// All reported steps, including failed and skipped ones.
    pub(crate) steps_total: usize,
    /// Key of the first failed step. Null when no step failed.
    pub(crate) failed_step_key: Option<String>,
    /// Summed duration in milliseconds of the steps up to and including the first failed one.
    /// A step without a reported duration counts as 0. Null when no step failed.
    pub(crate) time_to_failure_ms: Option<u64>,
    /// Every reported step in order, each `passed`, `failed` or `skipped`.
    pub(crate) steps: Vec<RunStepResult>,
    /// The agent's short text about what happened. Null when the agent sent none.
    pub(crate) agent_text: Option<String>,
}
