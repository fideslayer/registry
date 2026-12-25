use super::{ApiError, AppState, RunSuite};
use crate::modules::api::service::run_suites_shared::run_suite_status;

/// Loads Run Suites (optionally only those containing `run_id`) with current run status and synthesis projections.
pub(crate) fn list_run_suites(state: &AppState, run_id: Option<&str>) -> Result<Vec<RunSuite>, ApiError> {
    state.with_db(|db| {
        let runs = super::load_runs(db)?;
        let flows = super::load_flows(db)?;
        Ok(super::load_run_suites(db)?
            .into_iter()
            .filter(|suite| run_id.is_none_or(|id| suite.run_ids.iter().any(|run| run == id)))
            .map(|mut check| {
                check.status = run_suite_status(&check, &runs);
                check.synthesis = super::run_suite_synthesis(&check, &runs, &flows);
                check
            })
            .collect())
    })
}

#[cfg(test)]
#[path = "run_suites.list.service.tests.rs"]
mod tests;
