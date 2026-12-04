use super::{ComparisonKey, ComparisonStatus, RunComparison, StoredRun};
use super::super::{BaselineSelection, ComparisonVerdict, RecommendedAction};
use crate::modules::api::service::comparison_helpers::{comparison_run_summary, evidence_links};

/// Builds the response used when a Run has no compatible comparison baseline.
pub(crate) fn inconclusive_comparison(
    current: &StoredRun,
    comparison_key: ComparisonKey,
    reason: &str,
) -> RunComparison {
    RunComparison {
        verdict: ComparisonVerdict::Inconclusive,
        current_run_id: current.run.id.clone(),
        baseline_run_id: None,
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: None,
            reason: Some(reason.to_string()),
        },
        baseline_run: None,
        current_run: comparison_run_summary(current),
        meaningful_changes: Vec::new(),
        evidence_links: evidence_links(current, None),
        recommended_action: RecommendedAction::ManualReview,
        comparison_status: ComparisonStatus::Inconclusive,
        reason: Some(reason.to_string()),
    }
}
