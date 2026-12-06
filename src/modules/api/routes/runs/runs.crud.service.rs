use axum::http::HeaderMap;
use super::{
    create_stored_run_for_flow, load_flow, normalized_system_id, now_iso,
    require_system_action, required_flow_system_id, save_run, ApiError, AppState, CreateRunOptions,
    update_run_locked, CreateRunRequest, Run, UpdateRunRequest,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_crud_authorized_access::load_authorized_run;
#[path = "runs.review_update_projection.rs"]
/// Applies user-authored review changes to Run projections.
mod review_update_projection;
pub(crate) use review_update_projection::apply_review_update as apply_update;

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
            normalized_system_id(reference.scoped_system_id().unwrap_or_default())?;
            if reference.scoped_system_id().unwrap_or_default() != system_id {
                return Err(ApiError::BadRequest(
                    "run environment must belong to the selected flow system".to_string(),
                ));
            }
            Ok(reference)
        })
        .transpose()?;
    let stored = create_stored_run_for_flow(state, &flow, CreateRunOptions {
        environment,
        github: None,
    }).await?;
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
    load_authorized_run(state, headers, run_id, SystemAction::ViewReport).await?;
    state.with_db(|db| update_run_locked(db, run_id, request))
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
