use std::cmp::Ordering;

use super::super::{ComparisonStatus, ComparisonVerdict, RecommendedAction, Run, RunStatus};

/// Classifies the current run relative to a completed baseline.
pub(crate) fn comparison_verdict(baseline: &Run, current: &Run) -> ComparisonVerdict {
    if current.status == RunStatus::Done && baseline.status != RunStatus::Done {
        return ComparisonVerdict::Improved;
    }
    if current.status != RunStatus::Done && baseline.status == RunStatus::Done {
        return ComparisonVerdict::Regressed;
    }
    match (baseline.agent_result, current.agent_result) {
        (Some(base), Some(now)) => match now.partial_cmp(&base) {
            Some(Ordering::Greater) => ComparisonVerdict::Improved,
            Some(Ordering::Less) => ComparisonVerdict::Regressed,
            Some(Ordering::Equal) | None => ComparisonVerdict::Unchanged,
        },
        _ => ComparisonVerdict::Inconclusive,
    }
}

/// Selects the release action required by a comparison outcome.
pub(crate) const fn recommended_action(
    verdict: &ComparisonVerdict,
    status: &ComparisonStatus,
) -> RecommendedAction {
    match (verdict, status) {
        (_, ComparisonStatus::Inconclusive) => RecommendedAction::ManualReview,
        (_, ComparisonStatus::Degraded | ComparisonStatus::Partial) => RecommendedAction::Investigate,
        (ComparisonVerdict::Regressed, _) => RecommendedAction::BlockRelease,
        (ComparisonVerdict::Improved | ComparisonVerdict::Unchanged, _) => RecommendedAction::NoAction,
        (ComparisonVerdict::Inconclusive, _) => RecommendedAction::ManualReview,
    }
}
