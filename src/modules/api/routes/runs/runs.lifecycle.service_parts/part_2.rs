/// Applies the manager stop outcome while preserving the historical error behavior.
fn apply_manager_stop_result(stored: &mut StoredRun, result: Result<Value, String>) {
    match result {
        Ok(result) => {
            stored.manager_current = None;
            stored.manager_last_result = Some(result);
            stored.run.status = RunStatus::Stopped;
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Err(error) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: {error}"));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
    }
}

/// Authorizes and records a review decision for a run.
pub(crate) async fn review_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
    request: ReviewRequest,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.review_decision = Some(request.decision);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());
    save_stored_run(state, &stored)?;
    Ok(stored.run)
}

/// Authorizes and archives a run.
pub(crate) async fn archive_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.archived_at.get_or_insert_with(now_iso);
    save_stored_run(state, &stored)?;
    Ok(stored.run)
}

/// Authorizes and restores an archived run.
pub(crate) async fn unarchive_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.archived_at = None;
    save_stored_run(state, &stored)?;
    Ok(stored.run)
}

/// Performs the `load_authorized_run` internal operation.
async fn load_authorized_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
    action: SystemAction,
) -> Result<StoredRun, ApiError> {
    let stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound))?;
    require_system_action(state, headers, required_flow_system_id(&flow)?, action).await?;
    Ok(stored)
}

/// Performs the `save_stored_run` internal operation.
fn save_stored_run(state: &AppState, stored: &StoredRun) -> Result<(), ApiError> {
    state.with_db(|db| save_run(db, stored))
}
