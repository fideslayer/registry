use crate::modules::api::service::systems_route::PrGateApproval;
use crate::modules::api::service::{ReviewDecision, ReviewerKind, Run, RunStatus};

#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Gate verdict. Only `approved` lets the pull request pass.
pub(crate) enum Verdict {
    /// The Run has not finished or has no review yet.
    Pending,
    /// The Run passed review, or a reviewer granted an exception.
    Approved,
    /// The Run failed, stopped, or blocked before review.
    Failed,
    /// A reviewer blocked the Run.
    Rejected,
    /// A changed area has no passing check with evidence: No Go, not covered.
    NotCovered,
}

/// Orders verdicts from least to most severe. Failed is the worst.
pub(super) const fn severity(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Approved => 0,
        Verdict::Pending => 1,
        Verdict::NotCovered => 2,
        Verdict::Rejected => 3,
        Verdict::Failed => 4,
    }
}

/// True for a Done run that passes review but waits for a person under `human_review`.
/// The verdict and the hold log both use this, so they cannot disagree.
const fn held(run: &Run, approval: PrGateApproval) -> bool {
    matches!(approval, PrGateApproval::HumanReview)
        && matches!(run.status, RunStatus::Done)
        && matches!(run.review_decision, Some(ReviewDecision::Pass | ReviewDecision::Exception))
        && !matches!(run.reviewer_kind, Some(ReviewerKind::Human))
}

/// Logs a Run that is held for a person. Call it once for the Run that decided the lookup.
pub(super) fn log_held(system_id: &str, run: &Run, approval: PrGateApproval) {
    if held(run, approval) {
        tracing::info!(%system_id, run_id = %run.id, "PR gate held: human review required");
    }
}

/// Maps a Run to a verdict. A failed, stopped or blocked Run always fails the gate. Under
/// `human_review`, a passing review counts only when a person recorded it.
pub(super) const fn verdict(run: &Run, approval: PrGateApproval) -> Verdict {
    match run.status {
        RunStatus::Failed | RunStatus::Stopped | RunStatus::Blocked => Verdict::Failed,
        RunStatus::Done => match run.review_decision {
            Some(ReviewDecision::Pass | ReviewDecision::Exception) => {
                if held(run, approval) {
                    Verdict::Pending
                } else {
                    Verdict::Approved
                }
            }
            Some(ReviewDecision::Block) => Verdict::Rejected,
            None => Verdict::Pending,
        },
        RunStatus::Ready | RunStatus::Initializing | RunStatus::Running => Verdict::Pending,
    }
}
