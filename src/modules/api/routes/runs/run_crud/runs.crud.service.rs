use axum::http::HeaderMap;

/// Creates Runs for the REST path.
#[path = "runs.crud.create.rs"]
mod create;
pub(crate) use create::create_run;

use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;
use super::{
    create_stored_run_for_flow, load_flow, normalized_system_id,
    require_system_action_origin, required_flow_system_id, ApiError, AppState, CreateRunOptions,
    soft_delete_run_locked, update_run_locked, CreateRunRequest, Run, UpdateRunRequest,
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
    let (stored, origin, _) = crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run_with_origin(
        state,
        headers,
        run_id,
        SystemAction::ViewReport,
    )
    .await?;
    if let Some(decision) = request.review_decision {
        use crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::{require_review, reviewer_of};
        require_review(state, run_id, decision, reviewer_of(&origin))?;
    }
    state.with_db(|db| update_run_locked(db, run_id, &stored.run.flow_id, request))
}

/// Soft-deletes a Run after authorization and retains the row for audit and artifact retention.
///
/// The earlier read only authorizes the Flow. The status check and the write run under the
/// Run row lock in `soft_delete_run_locked`.
pub(crate) async fn delete_run(
    state: &AppState,
    headers: &HeaderMap,
    run_id: &str,
) -> Result<Run, ApiError> {
    let stored =
        load_authorized_run(state, headers, run_id, SystemAction::ViewReport).await?;
    state.with_db(|db| soft_delete_run_locked(db, run_id, &stored.run.flow_id))
}
