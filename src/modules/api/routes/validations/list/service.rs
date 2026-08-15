use super::{ApiError, AppState, Validation};
use crate::modules::api::service::validations_shared::validation_status;

/// Loads validations with current run status and synthesis projections.
pub(crate) fn list_validations(state: &AppState) -> Result<Vec<Validation>, ApiError> {
    state.with_db(|db| {
        let runs = super::load_runs(db)?;
        let flows = super::load_flows(db)?;
        Ok(super::load_validations(db)?
            .into_iter()
            .map(|mut check| {
                check.status = validation_status(&check, &runs);
                check.synthesis = super::validation_synthesis(&check, &runs, &flows);
                check
            })
            .collect())
    })
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
