use serde::{Deserialize, Serialize};

/// Run trigger sources used by the product API server.
#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunTrigger {
    /// User-started run.
    #[default]
    Manual,
}

/// Review decision states used by the product API server.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    /// Pass state for this API enum.
    Pass,
    /// Block state for this API enum.
    Block,
    /// Exception state for this API enum.
    Exception,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Who recorded a review decision on a Run.
pub enum ReviewerKind {
    /// An agent, or any token-based caller.
    Agent,
    /// A person signed in to the product.
    Human,
}

impl super::Run {
    /// Records a review decision, its time and its reviewer kind on the Run.
    pub(crate) fn record_review(&mut self, decision: ReviewDecision) {
        self.review_decision = Some(decision);
        // shortcut: Auth Service returns only allow, so a user token and an API token look alike.
        // Every review records agent. Upgrade when Auth Service returns the principal kind (#290).
        self.reviewer_kind = Some(ReviewerKind::Agent);
        self.reviewed_at = Some(super::super::now_iso());
    }
}
