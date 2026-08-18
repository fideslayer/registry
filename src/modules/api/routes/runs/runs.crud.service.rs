use axum::http::HeaderMap;

use super::{
    create_run_for_flow, empty_to_none, load_flow, load_run, normalized_system_id, now_iso,
    require_system_action, required_flow_system_id, save_run, ApiError, AppState, CreateRunOptions,
    CreateRunRequest, Run, RunTrigger, UpdateRunRequest,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

#[cfg(test)]
#[path = "runs.crud.service_tests.rs"]
mod runs_crud_service_tests;

/// Creates a Run after authorizing execution for the selected Flow's System.
pub(crate) async fn create_run(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateRunRequest,
) -> Result<Run, ApiError> {
    let flow = state.with_db(|db| load_flow(db, &request.flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = required_flow_system_id(&flow)?;
    require_system_action(state, headers, system_id, SystemAction::TriggerRun).await?;
    let environment = request
        .environment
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

/// Reads a Run after authorizing report visibility for the owning System.
pub(crate) async fn get_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
) -> Result<Run, ApiError> {
    Ok(
        load_authorized_run(state, headers, run_id, SystemAction::ViewReport)
            .await?
            .run,
    )
}

/// Updates the human-review projection without allowing runtime execution data to be overwritten.
pub(crate) async fn update_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
    request: UpdateRunRequest,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, run_id, SystemAction::ViewReport).await?;
    apply_update(&mut stored.run, request);
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}

/// Soft-deletes a Run after authorization and retains the row for audit and artifact retention.
pub(crate) async fn delete_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, run_id, SystemAction::ViewReport).await?;
    if matches!(
        stored.run.status,
        super::RunStatus::Initializing | super::RunStatus::Running
    ) {
        return Err(ApiError::BadRequest(
            "stop a running Run before soft-deleting it".to_string(),
        ));
    }
    stored.run.deleted_at = Some(now_iso());
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}

/// Applies an editable human review update to a Run.
pub(crate) fn apply_update(run: &mut Run, request: UpdateRunRequest) {
    if let Some(decision) = request.review_decision {
        run.review_decision = Some(decision);
        run.reviewed_at = Some(now_iso());
    }
    if let Some(note) = request.review_note {
        run.review_note = empty_to_none(Some(note));
    }
}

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
