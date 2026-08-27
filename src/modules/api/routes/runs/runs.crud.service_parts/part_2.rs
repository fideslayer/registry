/// Performs the `load_authorized_run` internal operation.
async fn load_authorized_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
    action: SystemAction,
) -> Result<super::StoredRun, ApiError> {
    let stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound))?;
    require_system_action(state, headers, required_flow_system_id(&flow)?, action).await?;
    Ok(stored)
}
