use super::super::{load_flows, load_runs, ApiError, AppState, Flow, Run, StoredRun};

/// Returns the owning system for a run when its flow remains available.
pub(crate) fn run_belongs_to_viewable_system(run: &Run, flows: &[Flow]) -> Option<String> {
    flows
        .iter()
        .find(|flow| flow.id == run.flow_id)
        .and_then(|flow| flow.system_id.clone())
}

/// Loads runs together with the flows that determine their system scope.
pub(crate) fn load_runs_with_flows(
    state: &AppState,
) -> Result<(Vec<StoredRun>, Vec<Flow>), ApiError> {
    state.with_db(|db| Ok((load_runs(db)?, load_flows(db)?)))
}
