use axum::http::HeaderMap;

use super::{ApiError, AppState, ExecuteRunRequest, Run, RunExecutionTarget, RunStatus};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

#[cfg(test)]
#[path = "runs.lifecycle.execution_tests.rs"]
mod execution_tests;

/// Records a user's local-agent handoff for a ready Run.
///
/// Local agents run outside `FidesLayer`, so this operation deliberately does not
/// call Runtime Agent Manager or advance the Run out of `ready`. Managed remote
/// execution will call that runtime after it is implemented.
pub(crate) async fn execute_run(
    state: &AppState,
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
    ensure_local_agent_handoff(request.execution_target)?;
    stored.run.execution_target = Some(request.execution_target);
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    Ok(stored.run)
}

/// Allows only user-owned local-agent handoffs until managed remote execution exists.
fn ensure_local_agent_handoff(execution_target: RunExecutionTarget) -> Result<(), ApiError> {
    match execution_target {
        RunExecutionTarget::LocalAgent => Ok(()),
        RunExecutionTarget::Remote => Err(ApiError::BadRequest(
            "managed remote execution is not available yet".to_string(),
        )),
    }
}
