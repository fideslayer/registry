use serde_json::Value;

use super::super::{ComparisonKey, ComparisonRunSummary, RunStatus, StoredRun};

/// Returns whether a completed candidate can serve as the prior comparable run.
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

/// Builds the comparison identity for a stored run.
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

/// Projects stored-run facts used by comparison responses.
pub(crate) fn comparison_run_summary(stored: &StoredRun) -> ComparisonRunSummary {
    ComparisonRunSummary {
        run_id: stored.run.id.clone(),
        status: stored.run.status,
        agent_result: stored.run.agent_result,
        environment: comparison_key(stored).environment,
        completed_at: stored.run.finished_at.clone(),
    }
}

/// Returns sorted report-question keys when answers are object-shaped.
pub(crate) fn report_question_keys(answers: Option<&Value>) -> Option<Vec<String>> {
    let mut keys = answers?.as_object()?.keys().cloned().collect::<Vec<_>>();
    keys.sort();
    Some(keys)
}

/// Returns whether a stored run has the requested comparison identity.
fn comparison_key_matches(stored: &StoredRun, key: &ComparisonKey) -> bool {
    let candidate_key = comparison_key(stored);
    candidate_key.flow_id == key.flow_id && candidate_key.environment == key.environment
}

/// Returns the deterministic environment identity for legacy runs.
fn default_environment_ref() -> super::super::EnvironmentRef {
    super::super::EnvironmentRef::parse("00000000-0000-0000-0000-000000000000", "default")
        .expect("static comparison environment")
}
