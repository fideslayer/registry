use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{EnvironmentRef, RunStatus};

#[path = "runs.execution_target.rs"]
/// Defines the Run execution-target contract.
mod execution_target;

pub use execution_target::RunExecutionTarget;

#[path = "runs.review.rs"]
/// Defines review and trigger states for Run contracts.
mod review;

pub use review::{ReviewDecision, RunTrigger};

#[path = "runs.result_step.rs"]
/// Defines step results that local agents submit for a Run.
mod result_step;
pub use result_step::{RunStepResult, StepStatus};
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Who recorded a review decision on a Run.
pub enum ReviewerKind {
    /// An agent, or any token-based caller.
    Agent,
    /// A person signed in to the product.
    Human,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Run data used by the product API server.
pub struct Run {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Flow id value for this API data type.
    pub(crate) flow_id: String,
    /// Status value for this API data type.
    pub(crate) status: RunStatus,
    /// Confidence value for this API data type.
    pub(crate) confidence: Option<f64>,
    /// Agent result score from 0.0 to 1.0.
    #[serde(default, deserialize_with = "deserialize_agent_result")]
    pub(crate) agent_result: Option<f64>,
    /// Agent summary value for this API data type.
    pub(crate) agent_summary: Option<String>,
    /// Report value for this API data type.
    pub(crate) report: Option<String>,
    #[serde(default)]
    /// Structured report answers returned by the runtime agent.
    #[schema(value_type = Object)]
    pub(crate) report_answers: Option<Value>,
    /// Blocked bucket value for this API data type.
    pub(crate) blocked_bucket: Option<String>,
    /// Review decision value for this API data type.
    pub(crate) review_decision: Option<ReviewDecision>,
    /// Who recorded the review decision; absent for Runs never reviewed or reviewed before this field.
    pub(crate) reviewer_kind: Option<ReviewerKind>,
    /// Review note value for this API data type.
    pub(crate) review_note: Option<String>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
    /// Finished at value for this API data type.
    pub(crate) finished_at: Option<String>,
    /// Reviewed at value for this API data type.
    pub(crate) reviewed_at: Option<String>,
    /// Archived at value for this API data type.
    pub(crate) archived_at: Option<String>,
    #[serde(default)]
    /// Soft-deletion timestamp; deleted Runs are not returned by product APIs.
    pub(crate) deleted_at: Option<String>,
    #[serde(default)]
    /// Source that created the run.
    pub(crate) trigger: RunTrigger,
    #[serde(default)]
    /// Explicit System-scoped deployment Environment for the application under
    /// test. This identifies target context only; it never selects the agent
    /// runtime, container, or execution location.
    pub(crate) environment: Option<EnvironmentRef>,
    #[serde(default)]
    /// Explicit agent execution layer selected only after the target environment
    /// has been chosen. This controls where the agent runs, not what deployment
    /// or prompt context it tests.
    pub(crate) execution_target: Option<RunExecutionTarget>,
    /// Verification steps reported by a local agent; set once.
    #[serde(default)]
    pub(crate) steps: Option<Vec<RunStepResult>>,
    /// Evidence strength derived from the submitted steps.
    #[serde(default)]
    pub(crate) evidence_strength: Option<String>,
}

pub(crate) use super::stored_types::StoredRun;

#[path = "runs.agent_result_decoding.rs"]
/// Isolates legacy agent-result decoding from run data contracts.
mod agent_result_decoding;

use agent_result_decoding::deserialize_agent_result;
