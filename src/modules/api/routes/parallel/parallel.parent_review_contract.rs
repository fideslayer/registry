use serde::{Deserialize, Serialize};

use crate::modules::api::service::RecommendedAction;

use super::AgentOutcome;

/// Compact review result synthesized for the parent run.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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

/// Parent review verdict after merging child-agent evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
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
