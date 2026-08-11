use super::{
    empty_to_none, load_run, now_iso, save_run, ApiError, AppState, ReviewDecision, Run, RunStatus,
};

/// Stop a run locally without calling the runtime manager.
pub(crate) fn stop_run_state(state: &AppState, run_id: &str) -> Result<Run, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.status = RunStatus::Stopped;
    stored.run.finished_at.get_or_insert_with(now_iso);
    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(stored.run)
}

/// Records a review decision through shared product state transitions.
pub(crate) fn review_run_state(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    note: Option<String>,
) -> Result<Run, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.review_decision = Some(decision);
    stored.run.review_note = empty_to_none(note);
    stored.run.reviewed_at = Some(now_iso());
    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(stored.run)
}
