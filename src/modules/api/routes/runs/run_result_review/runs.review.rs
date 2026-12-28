use serde::{Deserialize, Serialize};

/// Run trigger sources used by the product API server.
#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunTrigger {
    /// User-started run.
    #[default]
    Manual,
}

/// Start of the review note that says an earlier pass was cleared.
const CLEARED_PASS_NOTICE: &str = "An earlier pass was cleared";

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
    /// Every review records agent: Auth Service returns only allow, so a person's
    /// session and an API token look alike (#290).
    pub(crate) fn record_review(&mut self, decision: ReviewDecision) {
        // shortcut: record the kind as agent until Auth Service returns the principal kind (#290).
        self.set_review(decision, ReviewerKind::Agent);
    }

    /// Records a review with the reviewer kind the credential proves.
    pub(crate) fn record_review_as(&mut self, decision: ReviewDecision, kind: ReviewerKind) {
        self.set_review(decision, kind);
    }

    /// Clears a pass recorded before the Run had a result, so it cannot judge that result.
    /// Returns true when it cleared a pass.
    pub(crate) fn clear_unfinished_pass(&mut self) -> bool {
        let unfinished = matches!(
            self.status,
            super::RunStatus::Ready | super::RunStatus::Initializing | super::RunStatus::Running
        );
        let cleared = unfinished && self.review_decision == Some(ReviewDecision::Pass);
        if cleared {
            self.review_decision = None;
            self.reviewer_kind = None;
            self.reviewed_at = None;
            let now = super::super::now_iso();
            let earlier = self
                .review_note
                .take()
                .map(|old| format!(" Earlier note: {old}"))
                .unwrap_or_default();
            self.review_note = Some(format!(
                "{CLEARED_PASS_NOTICE} on {now}: the Run had no result when it passed. Review the Run again after it finishes.{earlier}"
            ));
        }
        cleared
    }

    /// Sets the decision, time and reviewer kind; the one path every review writes through.
    fn set_review(&mut self, decision: ReviewDecision, kind: ReviewerKind) {
        self.review_decision = Some(decision);
        self.reviewer_kind = Some(kind);
        self.reviewed_at = Some(super::super::now_iso());
        if self
            .review_note
            .as_deref()
            .is_some_and(|note| note.starts_with(CLEARED_PASS_NOTICE))
        {
            self.review_note = None;
        }
    }
}
