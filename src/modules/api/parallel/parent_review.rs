use super::super::{
    ComparisonStatus, ComparisonVerdict, ParallelismReview, ParallelismStatus, ParentReviewResult,
    ParentVerdict, RecommendedAction, RunComparison, RunStatus, StoredRun,
};

/// Produces the parent-level review verdict from comparison and parallelism facts.
pub(crate) fn parent_review_result(
    stored: &StoredRun,
    comparison: &RunComparison,
    parallelism: &ParallelismReview,
) -> ParentReviewResult {
    let child_blocked = parallelism.agent_outcomes.iter().any(|outcome| outcome.verdict.as_deref() == Some("blocked"));
    let child_degraded = parallelism.parallelism_status == ParallelismStatus::Degraded;
    let verdict = if child_blocked || comparison.verdict == ComparisonVerdict::Regressed {
        ParentVerdict::Blocked
    } else if child_degraded || comparison.comparison_status != ComparisonStatus::Complete {
        ParentVerdict::Degraded
    } else if stored.run.status == RunStatus::Done {
        ParentVerdict::Pass
    } else {
        ParentVerdict::NeedsHumanReview
    };
    ParentReviewResult {
        recommended_action: recommended_action(&verdict, comparison),
        summary: parent_review_summary(stored, parallelism),
        agent_outcomes: parallelism.agent_outcomes.clone(),
        merge_notes: parallelism.merge_notes.clone(),
        verdict,
    }
}

/// Maps a parent verdict to its release action.
fn recommended_action(verdict: &ParentVerdict, comparison: &RunComparison) -> RecommendedAction {
    match verdict {
        ParentVerdict::Blocked => RecommendedAction::BlockRelease,
        ParentVerdict::Degraded | ParentVerdict::NeedsHumanReview => RecommendedAction::Investigate,
        ParentVerdict::Pass => comparison.recommended_action.clone(),
    }
}

/// Formats the parent-review merge summary.
fn parent_review_summary(stored: &StoredRun, parallelism: &ParallelismReview) -> String {
    let summary = stored.run.agent_summary.as_deref().unwrap_or("Run completed without an agent summary.");
    format!("{} child agents merged. {summary}", parallelism.agent_outcomes.len())
}
