use crate::modules::api::service::{ChangeKind, PlanDecision, RunPlan};

use crate::modules::api::service::miss_cause::MissCause;

/// What one earlier Go Run tells about the missed area.
pub(super) struct Facts<'plan> {
    /// Plan saved for the Run; none when the Run has no plan.
    pub(super) plan: Option<&'plan RunPlan>,
    /// The Run belongs to the pull request or commit where the gap was found.
    pub(super) same_target: bool,
    /// A Flow of the System carries the area kind as a tag.
    pub(super) flow_for_kind: bool,
    /// `evidence_strength` the Run recorded.
    pub(super) strength: Option<&'plan str>,
    /// At least one step of the Run attached an evidence reference.
    pub(super) has_evidence: bool,
}

/// Names why the Run missed the area. `None` means the Run is not affected.
pub(super) fn classify(kind: ChangeKind, facts: &Facts<'_>) -> Option<MissCause> {
    let no_check = if facts.flow_for_kind {
        MissCause::PlanSkippedArea
    } else {
        MissCause::NoFlow
    };
    let Some(plan) = facts.plan else {
        return Some(no_check);
    };
    let Some(area) = plan.areas.iter().find(|area| area.kind == kind) else {
        // A plan lists every changed area, so a missing area was changed only where the gap hit.
        return facts.same_target.then_some(no_check);
    };
    if area.decision != PlanDecision::Covered || area.flow_id.is_none() {
        return Some(MissCause::NoFlow);
    }
    Some(if !facts.has_evidence || facts.strength == Some("none") {
        MissCause::ReviewerPassedWithoutEvidence
    } else if facts.strength == Some("weaker") {
        MissCause::WeakEvidence
    } else {
        MissCause::CheckBlind
    })
}

#[cfg(test)]
#[path = "miss_reviews.classify_tests.rs"]
mod tests;
