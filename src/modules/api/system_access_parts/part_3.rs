/// Performs the `load_runs_with_flows` internal operation.
pub(crate) fn load_runs_with_flows(
    state: &AppState,
) -> Result<(Vec<StoredRun>, Vec<Flow>), ApiError> {
    state.with_db(|db| Ok((load_runs(db)?, super::load_flows(db)?)))
}
