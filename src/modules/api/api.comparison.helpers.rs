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

/// Meaningful changes operation for the product API server.
pub(crate) fn meaningful_changes(baseline: &Run, current: &Run) -> Vec<MeaningfulChange> {
    let mut changes = Vec::new();
    if baseline.status != current.status {
        changes.push(MeaningfulChange {
            change_type: "status".to_string(),
            label: "Run status changed".to_string(),
            baseline: Some(format!("{:?}", baseline.status).to_ascii_lowercase()),
            current: Some(format!("{:?}", current.status).to_ascii_lowercase()),
        });
    }
    if baseline.agent_result != current.agent_result {
        changes.push(MeaningfulChange {
            change_type: "agent_result".to_string(),
            label: "Agent score changed".to_string(),
            baseline: baseline.agent_result.map(|value| format!("{value:.2}")),
            current: current.agent_result.map(|value| format!("{value:.2}")),
        });
    }
    if baseline.report_answers != current.report_answers {
        changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report answers changed".to_string(),
            baseline: report_question_keys(baseline.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
            current: report_question_keys(current.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
        });
    }
    changes
}

/// Report question keys operation for the product API server.
pub(crate) fn report_question_keys(answers: Option<&Value>) -> Option<Vec<String>> {
    let mut keys = answers?.as_object()?.keys().cloned().collect::<Vec<_>>();
    keys.sort();
    Some(keys)
}

/// Missing evidence operation for the product API server.
pub(crate) const fn missing_evidence(stored: &StoredRun) -> bool {
    stored.manager_last_result.is_none() && stored.manager_current.is_none()
}

/// Recommended action operation for the product API server.
pub(crate) const fn recommended_action(
    verdict: &ComparisonVerdict,
    status: &ComparisonStatus,
) -> RecommendedAction {
    match (verdict, status) {
        (_, ComparisonStatus::Inconclusive) => RecommendedAction::ManualReview,
        (_, ComparisonStatus::Degraded | ComparisonStatus::Partial) => {
            RecommendedAction::Investigate
        }
        (ComparisonVerdict::Regressed, _) => RecommendedAction::BlockRelease,
        (ComparisonVerdict::Improved | ComparisonVerdict::Unchanged, _) => {
            RecommendedAction::NoAction
        }
        (ComparisonVerdict::Inconclusive, _) => RecommendedAction::ManualReview,
    }
}

/// Evidence links operation for the product API server.
pub(crate) fn evidence_links(
    current: &StoredRun,
    baseline: Option<&StoredRun>,
) -> Vec<ComparisonEvidenceLink> {
    vec![ComparisonEvidenceLink {
        label: "Evidence Bundle".to_string(),
        current_url: Some(format!("/api/v1/runs/{}/evidence", current.run.id)),
        baseline_url: baseline.map(|stored| format!("/api/v1/runs/{}/evidence", stored.run.id)),
    }]
}
