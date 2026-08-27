use std::cmp::Ordering;

use serde_json::Value;

use super::{
    ComparisonEvidenceLink, ComparisonKey, ComparisonRunSummary, ComparisonStatus,
    ComparisonVerdict, MeaningfulChange, RecommendedAction, Run, RunStatus, StoredRun,
};

/// Compatible baseline operation for the product API server.
pub(crate) fn compatible_baseline(
    current: &StoredRun,
    candidate: &StoredRun,
    comparison_key: &ComparisonKey,
) -> bool {
    candidate.run.id != current.run.id
        && candidate.run.finished_at.is_some()
        && current.run.finished_at.is_some()
        && candidate.run.finished_at < current.run.finished_at
        && matches!(
            candidate.run.status,
            RunStatus::Done | RunStatus::Failed | RunStatus::Blocked | RunStatus::Stopped
        )
        && comparison_key_matches(candidate, comparison_key)
}

/// Comparison key operation for the product API server.
pub(crate) fn comparison_key(stored: &StoredRun) -> ComparisonKey {
    ComparisonKey {
        flow_id: stored.run.flow_id.clone(),
        flow_version: report_question_keys(stored.run.report_answers.as_ref())
            .map(|keys| keys.join("|"))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "unversioned".to_string()),
        environment: stored
            .run
            .environment
            .clone()
            .unwrap_or_else(default_environment_ref),
    }
}

/// Comparison key matches operation for the product API server.
fn comparison_key_matches(stored: &StoredRun, key: &ComparisonKey) -> bool {
    let candidate_key = comparison_key(stored);
    candidate_key.flow_id == key.flow_id && candidate_key.environment == key.environment
}

/// Comparison run summary operation for the product API server.
pub(crate) fn comparison_run_summary(stored: &StoredRun) -> ComparisonRunSummary {
    ComparisonRunSummary {
        run_id: stored.run.id.clone(),
        status: stored.run.status,
        agent_result: stored.run.agent_result,
        environment: comparison_key(stored).environment,
        completed_at: stored.run.finished_at.clone(),
    }
}

/// Performs the `default_environment_ref` internal operation.
fn default_environment_ref() -> super::EnvironmentRef {
    super::EnvironmentRef::parse("00000000-0000-0000-0000-000000000000", "default")
        .expect("static comparison environment")
}

/// Comparison verdict operation for the product API server.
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
