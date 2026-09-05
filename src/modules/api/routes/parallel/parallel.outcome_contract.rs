use serde::{Deserialize, Serialize};

/// One child-agent outcome included in the merged parent result.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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
