use serde::{Deserialize, Serialize};

/// Bounded parallel child-agent policy for a flow run.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AgentPolicy {
    /// User-requested child-agent count before clamping.
    pub(crate) requested_agent_count: u8,
    /// Effective child-agent count after product bounds are applied.
    pub(crate) effective_agent_count: u8,
    /// Child-agent roles sent to the runtime.
    pub(crate) roles: Vec<AgentRoleAssignment>,
    /// Parallelism status for this run.
    pub(crate) parallelism_status: ParallelismStatus,
    /// Degradation reason when requested parallelism is constrained.
    pub(crate) degraded_reason: Option<String>,
}

/// Role assignment for one child agent under a parent run.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AgentRoleAssignment {
    /// Stable child-agent run identifier.
    pub(crate) agent_run_id: String,
    /// Role name for this child agent.
    pub(crate) role: String,
    /// Natural-language mission for this child agent.
    pub(crate) mission: String,
}

/// Parallel child-agent completeness states.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ParallelismStatus {
    /// Requested parallelism was fully planned and observed.
    Complete,
    /// Parallelism ran with partial or constrained evidence.
    Degraded,
    /// Only one agent is configured for this flow.
    SingleAgent,
}
