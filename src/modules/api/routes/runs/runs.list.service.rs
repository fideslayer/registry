use std::sync::Arc;

use axum::http::HeaderMap;

use super::{
    can_view_system, load_runs_with_flows, process_due_schedules, run_belongs_to_viewable_system,
    ApiError, AppState, Flow, Run,
};
use crate::modules::api::service::runs_status::refresh_running_run;

/// Lists runs visible to the request principal after refreshing runtime and schedule state.
pub(crate) async fn list_visible_runs(
    state: &Arc<AppState>,
    headers: &HeaderMap,
) -> Result<Vec<Run>, ApiError> {
    if let Err(err) = refresh_running_run(state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    if let Err(err) = process_due_schedules(state).await {
        eprintln!("failed to process schedules: {err}");
    }

    let (runs, flows) = load_runs_with_flows(state)?;
    let mut visible = Vec::new();
    for (run, system_id) in runs_with_systems(runs.into_iter().map(|item| item.run), &flows) {
        if can_view_system(state, headers, &system_id).await? {
            visible.push(run);
        }
    }
    Ok(visible)
}

/// Associates runs with the systems inherited from their flows, excluding orphaned runs.
pub(crate) fn runs_with_systems(
    runs: impl IntoIterator<Item = Run>,
    flows: &[Flow],
) -> Vec<(Run, String)> {
    runs.into_iter()
        .filter_map(|run| {
            run_belongs_to_viewable_system(&run, flows).map(|system_id| (run, system_id))
        })
        .collect()
}
