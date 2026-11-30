use crate::modules::api::service::{ReviewDecision, Run, RunStatus};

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
}

/// Orders verdicts from least to most severe. Failed is the worst.
pub(super) const fn severity(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Approved => 0,
        Verdict::Pending => 1,
        Verdict::Rejected => 2,
        Verdict::Failed => 3,
    }
}

/// Maps a Run to a verdict. A failed, stopped or blocked Run always fails the gate.
pub(super) const fn verdict(run: &Run) -> Verdict {
    match run.status {
        RunStatus::Failed | RunStatus::Stopped | RunStatus::Blocked => Verdict::Failed,
        RunStatus::Done => match run.review_decision {
            Some(ReviewDecision::Pass | ReviewDecision::Exception) => Verdict::Approved,
            Some(ReviewDecision::Block) => Verdict::Rejected,
            None => Verdict::Pending,
        },
        RunStatus::Ready | RunStatus::Initializing | RunStatus::Running => Verdict::Pending,
    }
}
