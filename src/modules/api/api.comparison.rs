use super::{
    BaselineSelection, ComparisonKey, ComparisonStatus, ComparisonVerdict, MeaningfulChange,
    RecommendedAction, RunComparison, StoredRun,
};

use crate::modules::api::service::comparison_helpers::{
    comparison_key, comparison_run_summary, comparison_verdict, compatible_baseline,
    evidence_links, meaningful_changes, missing_evidence, recommended_action, report_question_keys,
};

/// Run comparison operation for the product API server.
pub(crate) fn run_comparison(current: &StoredRun, all_runs: &[StoredRun]) -> RunComparison {
    let comparison_key = comparison_key(current);
    let baseline = all_runs
        .iter()
        .filter(|candidate| compatible_baseline(current, candidate, &comparison_key))
        .max_by_key(|candidate| candidate.run.finished_at.as_deref().unwrap_or(""));
    let Some(baseline) = baseline else {
        return inconclusive_comparison(current, comparison_key, "no_compatible_baseline");
    };
    let mut meaningful_changes = meaningful_changes(&baseline.run, &current.run);
    let report_questions_changed = report_question_keys(baseline.run.report_answers.as_ref())
        != report_question_keys(current.run.report_answers.as_ref());
    if report_questions_changed
        && !meaningful_changes
            .iter()
            .any(|change| change.change_type == "report_answers")
    {
        meaningful_changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report questions changed".to_string(),
            baseline: report_question_keys(baseline.run.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
            current: report_question_keys(current.run.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
        });
    }
    let verdict = comparison_verdict(&baseline.run, &current.run);
    let comparison_status = if report_questions_changed {
        ComparisonStatus::Partial
    } else if missing_evidence(current) || missing_evidence(baseline) {
        ComparisonStatus::Degraded
    } else {
        ComparisonStatus::Complete
    };
    let reason = match comparison_status {
        ComparisonStatus::Partial => Some("report_questions_changed".to_string()),
        ComparisonStatus::Degraded => Some("evidence_missing".to_string()),
        ComparisonStatus::Complete | ComparisonStatus::Inconclusive => None,
    };
    let recommended_action = recommended_action(&verdict, &comparison_status);
    RunComparison {
        verdict,
        current_run_id: current.run.id.clone(),
        baseline_run_id: Some(baseline.run.id.clone()),
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: baseline.run.finished_at.clone(),
            reason: None,
        },
        baseline_run: Some(comparison_run_summary(baseline)),
        current_run: comparison_run_summary(current),
        meaningful_changes,
        evidence_links: evidence_links(current, Some(baseline)),
        recommended_action,
        comparison_status,
        reason,
    }
}

/// Inconclusive comparison operation for the product API server.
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
