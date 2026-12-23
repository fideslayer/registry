use std::sync::Arc;

use axum::http::HeaderMap;

use super::{
    can_view_system, load_runs_with_flows, run_belongs_to_viewable_system, ApiError, AppState,
    Flow, Run,
};
use crate::modules::api::service::runs_status::refresh_running_run;

/// Lists runs visible to the request principal after refreshing runtime state.
///
/// `system_id` and `flow_id` are optional conjunctive filters: when given, only
/// Runs matching every provided filter are considered, and authorization is
/// still evaluated per matched Run's owning System.
pub(crate) async fn list_visible_runs(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    system_id: Option<&str>,
    flow_id: Option<&str>,
) -> Result<Vec<Run>, ApiError> {
    crate::modules::api::service::reject_invalid_scoped_token(headers, &state.client).await?;
    if let Err(err) = refresh_running_run(state).await {
        eprintln!("failed to refresh running run: {err}");
    }

    let (runs, flows) = load_runs_with_flows(state)?;
    let mut visible = Vec::new();
    for (run, run_system_id) in runs_with_systems(
        runs.into_iter().map(|item| item.run),
        &flows,
        system_id,
        flow_id,
    ) {
        if can_view_system(state, headers, &run_system_id).await? {
            visible.push(run);
        }
    }
    Ok(visible)
}

/// Associates runs with the systems inherited from their flows, excluding orphaned runs
/// and any run that fails the optional `system_id`/`flow_id` filters.
pub(crate) fn runs_with_systems(
    runs: impl IntoIterator<Item = Run>,
    flows: &[Flow],
    system_id: Option<&str>,
    flow_id: Option<&str>,
) -> Vec<(Run, String)> {
    runs.into_iter()
        .filter(|run| flow_id.is_none_or(|wanted| run.flow_id == wanted))
        .filter_map(|run| {
            run_belongs_to_viewable_system(&run, flows).map(|owning_system_id| (run, owning_system_id))
        })
        .filter(|(_, owning_system_id)| system_id.is_none_or(|wanted| owning_system_id == wanted))
        .collect()
}
