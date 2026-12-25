use super::{ApiError, AppState, EvidenceRun, Run};
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::load_plan;

/// Pairs a Run with its saved plan; the caller authorizes the access first.
pub(crate) fn evidence_run(state: &AppState, run: Run) -> Result<EvidenceRun, ApiError> {
    let plan = state.with_db(|db| load_plan(db, &run.id))?;
    Ok(EvidenceRun { run, plan })
}
