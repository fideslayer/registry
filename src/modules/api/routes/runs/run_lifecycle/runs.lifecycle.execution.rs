use axum::http::HeaderMap;

use super::{
    load_flow, ApiError, AppState, ExecuteRunRequest, Run, RunExecutionTarget, RunStatus,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::run_create_service::start_manager_run;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

#[cfg(test)]
#[path = "runs.lifecycle.execution_tests.rs"]
mod execution_tests;

/// Starts a ready Run through the selected execution target.
///
/// Local agents run outside `FidesLayer`; remote execution launches the configured
/// Runtime Agent Manager and persists its startup state.
pub(crate) async fn execute_run(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
    request: ExecuteRunRequest,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::TriggerRun).await?;
    if stored.run.status != RunStatus::Ready {
        return Err(ApiError::BadRequest(
            "only a ready Run can be started".to_string(),
        ));
    }
    let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound))?;
    stored.run.execution_target = Some(request.execution_target);
    if matches!(request.execution_target, RunExecutionTarget::Remote) {
        start_manager_run(state, &flow, &mut stored).await?;
    }
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    // A failed remote start must not leave the check in progress.
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok(stored.run)
}
