use super::{now_iso, RunStatus, StoredRun, Value};

#[cfg(test)]
#[path = "runs.lifecycle.stop_outcome_tests.rs"]
mod stop_outcome_tests;
#[cfg(test)]
#[path = "runs.lifecycle.stop_failure_tests.rs"]
mod stop_failure_tests;

/// Applies the manager stop outcome while preserving the historical error behavior.
pub(super) fn apply_manager_stop_result(stored: &mut StoredRun, result: Result<Value, String>) {
    match result {
        Ok(result) => {
            stored.manager_current = None;
            stored.manager_last_result = Some(result);
            stored.run.status = RunStatus::Stopped;
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Err(error) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: {error}"));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
    }
}
