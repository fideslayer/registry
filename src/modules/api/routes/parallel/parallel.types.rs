use serde::{Deserialize, Serialize};

use super::RecommendedAction;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Bounded parallel child-agent policy for a flow run.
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

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Role assignment for one child agent under a parent run.
pub struct AgentRoleAssignment {
    /// Stable child-agent run identifier.
    pub(crate) agent_run_id: String,
    /// Role name for this child agent.
    pub(crate) role: String,
    /// Natural-language mission for this child agent.
    pub(crate) mission: String,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Parallel child-agent completeness states.
pub enum ParallelismStatus {
    /// Requested parallelism was fully planned and observed.
    Complete,
    /// Parallelism ran with partial or constrained evidence.
    Degraded,
    /// Only one agent is configured for this flow.
    SingleAgent,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Review status for child agents under one parent run.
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

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// One child-agent outcome included in the merged parent result.
pub struct AgentOutcome {
    /// Child-agent run identifier.
    pub(crate) agent_run_id: String,
    /// Child-agent role.
    pub(crate) role: String,
    /// Child-agent execution status.
    pub(crate) status: String,
    /// Child-agent product verdict, when reported.
    pub(crate) verdict: Option<String>,
    /// Child-agent summary, when reported.
    pub(crate) summary: Option<String>,
    /// Evidence references produced by this child agent.
    pub(crate) evidence_refs: Vec<String>,
    /// Reason this child outcome is degraded, timed out, or missing.
    pub(crate) degraded_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Compact review result synthesized for the parent run.
pub struct ParentReviewResult {
    /// Parent-level verdict after union-plus-severity merge.
    pub(crate) verdict: ParentVerdict,
    /// Recommended reviewer action.
    pub(crate) recommended_action: RecommendedAction,
    /// One-sentence merged review summary.
    pub(crate) summary: String,
    /// Child-agent outcome summaries included in the merge.
    pub(crate) agent_outcomes: Vec<AgentOutcome>,
    /// Merge notes and uncertainty/degradation explanations.
    pub(crate) merge_notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Parent review verdict after merging child-agent evidence.
pub enum ParentVerdict {
    /// All credible child evidence supports passing the flow.
    Pass,
    /// One or more credible child agents found a product blocker.
    Blocked,
    /// Child evidence is incomplete or runtime-constrained.
    Degraded,
    /// Child evidence contradicts and needs a human reviewer.
    NeedsHumanReview,
}
