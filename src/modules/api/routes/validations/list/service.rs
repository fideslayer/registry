use super::{ApiError, AppState, Validation};
use crate::modules::api::service::validations_shared::validation_status;

/// Loads validations with current run status and synthesis projections.
pub(crate) fn list_validations(state: &AppState) -> Result<Vec<Validation>, ApiError> {
    let mut db = state.lock_db()?;
    let runs = super::load_runs(&mut db)?;
    let flows = super::load_flows(&mut db)?;
    let checks = super::load_validations(&mut db)?
        .into_iter()
        .map(|mut check| {
            check.status = validation_status(&check, &runs);
            check.synthesis = super::validation_synthesis(&check, &runs, &flows);
            check
        })
        .collect();
    drop(db);
    Ok(checks)
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
