use serde::{Deserialize, Serialize};

use super::{AgentOutcome, AgentPolicy, ParallelismStatus};

/// Review status for child agents under one parent run.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ParallelismReview {
    /// Child-agent policy used for this run.
    pub(crate) agent_policy: AgentPolicy,
    /// Observed child-agent outcomes from runtime output.
    pub(crate) agent_outcomes: Vec<AgentOutcome>,
    /// Merge notes that explain degraded or contradictory child evidence.
    pub(crate) merge_notes: Vec<String>,
    /// Overall parallel evidence status for the parent run.
    pub(crate) parallelism_status: ParallelismStatus,
}
