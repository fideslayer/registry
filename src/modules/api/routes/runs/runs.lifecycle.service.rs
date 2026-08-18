use axum::http::HeaderMap;

use super::{
    create_run_for_flow, empty_to_none, load_flow, load_run, normalized_system_id, now_iso,
    require_system_action, required_flow_system_id, save_run, ApiError, AppState, CreateRunOptions,
    ExecuteRunRequest, ReviewRequest, Run, RunExecutionTarget, RunStatus, RunTrigger,
    StartRunRequest, StoredRun, Value,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

#[cfg(test)]
#[path = "runs.lifecycle.service_tests.rs"]
mod runs_lifecycle_service_tests;

/// Authorizes and starts a manual run for a Flow.
pub(crate) async fn start_run(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: String,
    request: Option<StartRunRequest>,
) -> Result<Run, ApiError> {
    let flow = state.with_db(|db| load_flow(db, &flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = required_flow_system_id(&flow)?;
    let environment = request
        .and_then(|request| request.environment)
        .map(|reference| {
            normalized_system_id(reference.system_id())?;
            if reference.system_id() != system_id {
                return Err(ApiError::BadRequest(
                    "run environment must belong to the selected flow system".to_string(),
                ));
            }
            Ok(reference)
        })
        .transpose()?;
    require_system_action(state, headers, system_id, SystemAction::TriggerRun).await?;

    let stored = create_run_for_flow(
        state,
        &flow,
        CreateRunOptions {
            trigger: RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment,
        },
    )
    .await?;
    Ok(stored.run)
}

/// Records a user's local-agent handoff for a ready Run.
///
/// Local agents run outside FidesLayer, so this operation deliberately does not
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
    save_stored_run(state, &stored)?;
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

/// Authorizes, asks the manager to stop, and persists the stopped run.
pub(crate) async fn stop_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::TriggerRun).await?;
    let result = match state
        .client
        .post(format!("{}/stop", state.settings.manager_base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => Ok(response.json::<Value>().await?),
        Ok(response) => Err(format!("HTTP {}", response.status())),
        Err(error) => Err(error.to_string()),
    };
    apply_manager_stop_result(&mut stored, result);
    save_stored_run(state, &stored)?;
    Ok(stored.run)
}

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

fn save_stored_run(state: &AppState, stored: &StoredRun) -> Result<(), ApiError> {
    state.with_db(|db| save_run(db, stored))
}
