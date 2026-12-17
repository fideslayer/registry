use super::runs_plan_store::load_plan;
use crate::modules::api::service::{ApiError, AppState, ReviewDecision};

/// Rejects a pass or exception review of a Run that has no saved plan.
pub(crate) fn require_plan(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
) -> Result<(), ApiError> {
    if decision == ReviewDecision::Block {
        return Ok(());
    }
    match state.with_db(|db| load_plan(db, run_id))? {
        Some(_) => Ok(()),
        None => Err(ApiError::Conflict(
            "a Run without a saved plan cannot be reviewed pass".to_string(),
        )),
    }
}
