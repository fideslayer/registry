use super::{ApiError, RunStatus, StoredRun, Validation, ValidationStatus};

/// Projects a Validation status from its attached runs.
pub(crate) fn validation_status(check: &Validation, runs: &[StoredRun]) -> ValidationStatus {
    let attached = attached_runs(check, runs);
    if check.run_ids.is_empty() {
        return ValidationStatus::Pending;
    }
    if attached.len() != check.run_ids.len() {
        return ValidationStatus::Running;
    }
    if attached.iter().any(|stored| {
        stored.run.review_decision == Some(super::ReviewDecision::Block)
            || stored.run.status == RunStatus::Blocked
    }) {
        return ValidationStatus::Blocked;
    }
    if attached
        .iter()
        .any(|stored| matches!(stored.run.status, RunStatus::Failed | RunStatus::Stopped))
    {
        return ValidationStatus::Failed;
    }
    if attached.iter().any(|stored| {
        matches!(
            stored.run.status,
            RunStatus::Initializing | RunStatus::Running
        )
    }) {
        return ValidationStatus::Running;
    }
    ValidationStatus::Ready
}

/// Normalizes and validates selected flow ids.
pub(crate) fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(ApiError::BadRequest(error.to_string()));
    }
    Ok(ids)
}

/// Normalizes optional attached run ids.
pub(crate) fn normalize_optional_ids(ids: Vec<String>) -> Vec<String> {
    ids.into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect()
}

/// Performs the `attached_runs` internal operation.
fn attached_runs<'run>(check: &Validation, runs: &'run [StoredRun]) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|run_id| runs.iter().find(|stored| stored.run.id == *run_id))
        .collect::<Vec<_>>()
}
