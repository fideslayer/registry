use crate::modules::api::service::miss_cause::{
    Improvement, ImprovementKind, ImprovementState, MissCause,
};

/// Short name used in action ids and titles.
pub(super) const fn kind_name(kind: ImprovementKind) -> &'static str {
    match kind {
        ImprovementKind::AddFlow => "add_flow",
        ImprovementKind::EvidenceRule => "evidence_rule",
        ImprovementKind::PlanRule => "plan_rule",
        ImprovementKind::ReviewerRule => "reviewer_rule",
    }
}

/// Maps a cause to the improvement that closes it.
const fn offer_for(cause: MissCause) -> (ImprovementKind, &'static str) {
    match cause {
        MissCause::NoFlow | MissCause::CheckBlind => (
            ImprovementKind::AddFlow,
            "Draft a Flow that checks the area the way a real user sees it.",
        ),
        MissCause::PlanSkippedArea => (
            ImprovementKind::PlanRule,
            "Every plan must list this area when its files change.",
        ),
        MissCause::WeakEvidence => (
            ImprovementKind::EvidenceRule,
            "Steps for this area need a screenshot or log, not a text note.",
        ),
        MissCause::ReviewerPassedWithoutEvidence => (
            ImprovementKind::ReviewerRule,
            "A reviewer may not pass a Run for this area without evidence.",
        ),
    }
}

/// Builds one offered improvement per distinct kind, in the order the causes appear.
pub(super) fn offers(causes: &[MissCause], description: &str) -> Vec<Improvement> {
    let mut found: Vec<Improvement> = Vec::new();
    for &cause in causes {
        let (kind, detail) = offer_for(cause);
        if found.iter().any(|offer| offer.kind == kind) {
            continue;
        }
        let title = if kind == ImprovementKind::AddFlow {
            format!("Add Flow: {}", description.chars().take(60).collect::<String>())
        } else {
            detail.trim_end_matches('.').to_string()
        };
        found.push(Improvement {
            id: kind_name(kind).to_string(),
            kind,
            title,
            detail: detail.to_string(),
            state: ImprovementState::Offered,
        });
    }
    found
}
