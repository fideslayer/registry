use super::{StoredRun, Validation, ValidationStatus};

/// Determines whether attached Flow Runs are still pending synthesis.
pub(crate) fn synthesis_is_waiting(check: &Validation, runs: &[StoredRun]) -> bool {
    matches!(
        super::validation_status(check, runs),
        ValidationStatus::Pending | ValidationStatus::Running
    )
}

/// Selects the persisted Flow Runs attached to a Validation.
pub(crate) fn attached_runs<'run>(
    check: &Validation,
    runs: &'run [StoredRun],
) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|id| runs.iter().find(|stored| stored.run.id == *id))
        .collect()
}
