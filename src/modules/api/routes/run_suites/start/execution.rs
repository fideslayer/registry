use super::{
    create_stored_run_for_flow, load_flow, ApiError, AppState, CreateRunOptions, EnvironmentRef,
    Flow, Run,
};

/// Loads every Flow requested by a grouped `RunSuite` run.
pub(super) fn load_requested_flows(
    state: &AppState,
    flow_ids: &[String],
) -> Result<Vec<Flow>, ApiError> {
    state.with_db(|db| {
        let mut flows = Vec::new();
        for flow_id in flow_ids {
            let flow = load_flow(db, flow_id)?.ok_or_else(|| {
                ApiError::BadRequest(format!("flow '{flow_id}' is not configured"))
            })?;
            flows.push(flow);
        }
        Ok(flows)
    })
}

/// Creates ready Runs for every selected Flow.
pub(super) async fn start_runs(
    state: &std::sync::Arc<AppState>,
    flows: &[Flow],
    environment: &EnvironmentRef,
) -> Result<Vec<Run>, ApiError> {
    let mut runs = Vec::new();
    for flow in flows {
        let stored =
            create_stored_run_for_flow(state, flow, create_options(environment.clone())).await?;
        runs.push(stored.run);
    }
    Ok(runs)
}

/// Builds the Run creation options for a selected Environment.
const fn create_options(environment: EnvironmentRef) -> CreateRunOptions {
    CreateRunOptions {
        environment: Some(environment),
        github: None,
    }
}
