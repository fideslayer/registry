use super::{ApiError, AppState, RunSuite};
use crate::modules::api::service::run_suites_shared::run_suite_status;

/// Loads Run Suites with current run status and synthesis projections.
pub(crate) fn list_run_suites(state: &AppState) -> Result<Vec<RunSuite>, ApiError> {
    state.with_db(|db| {
        let runs = super::load_runs(db)?;
        let flows = super::load_flows(db)?;
        Ok(super::load_run_suites(db)?
            .into_iter()
            .map(|mut check| {
                check.status = run_suite_status(&check, &runs);
                check.synthesis = super::run_suite_synthesis(&check, &runs, &flows);
                check
            })
            .collect())
    })
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
