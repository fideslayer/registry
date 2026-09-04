use super::{StoredRun, RunSuite, RunSuiteStatus};

/// Determines whether attached Flow Runs are still pending synthesis.
pub(crate) fn synthesis_is_waiting(check: &RunSuite, runs: &[StoredRun]) -> bool {
    matches!(
        super::run_suite_status(check, runs),
        RunSuiteStatus::Pending | RunSuiteStatus::Running
    )
}

/// Selects the persisted Flow Runs attached to a `RunSuite`.
pub(crate) fn attached_runs<'run>(
    check: &RunSuite,
    runs: &'run [StoredRun],
) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|id| runs.iter().find(|stored| stored.run.id == *id))
        .collect()
}
