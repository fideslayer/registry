use axum::http::HeaderMap;

/// Creates Runs for the REST path.
#[path = "runs.crud.create.rs"]
mod create;
pub(crate) use create::create_run;

use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;
use super::{
    create_stored_run_for_flow, load_flow, normalized_system_id, now_iso,
    require_system_action_origin, required_flow_system_id, save_run, ApiError, AppState, CreateRunOptions,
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
    let (_, origin, _) = crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run_with_origin(
        state,
        headers,
        run_id,
        SystemAction::ViewReport,
    )
    .await?;
    let reviewer = crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::reviewer_of(&origin);
    let decision = request.review_decision;
    if let Some(decision) = decision {
        crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::require_review(
            state, run_id, decision, reviewer,
        )?;
    }
    let updated = state.with_db(|db| update_run_locked(db, run_id, request))?;
    if let Some(decision) = decision {
        crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::count_review(
            decision, reviewer,
        );
    }
    Ok(updated)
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
