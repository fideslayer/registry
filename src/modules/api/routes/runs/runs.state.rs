use super::{
    apply_run_result, empty_to_none, load_run, now_iso, save_run, ApiError, AppState,
    ReviewDecision, Run, RunStatus, SubmitRunResultRequest,
};

/// Stop a run locally without calling the runtime manager.
pub(crate) fn stop_run_state(state: &AppState, run_id: &str) -> Result<Run, ApiError> {
    let mut stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    stored.run.status = RunStatus::Stopped;
    stored.run.finished_at.get_or_insert_with(now_iso);
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}

/// Records a review decision through shared product state transitions.
pub(crate) fn review_run_state(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    note: Option<String>,
) -> Result<Run, ApiError> {
    let mut stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    stored.run.review_decision = Some(decision);
    stored.run.review_note = empty_to_none(note);
    stored.run.reviewed_at = Some(now_iso());
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}

/// Applies the one-time local-agent result to a Run (no per-user access check).
pub(crate) fn submit_run_result_state(
    state: &AppState,
    run_id: &str,
    request: SubmitRunResultRequest,
) -> Result<Run, ApiError> {
    let mut stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    apply_run_result(&mut stored.run, request)?;
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}
