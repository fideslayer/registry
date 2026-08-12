use axum::http::HeaderMap;

use super::{
    delete_persisted_flow, load_flow, load_runs, load_schedules, load_validations,
    require_system_action, save_flow, ApiError, AppState, Flow, UpdateFlowRequest,
};
use crate::modules::api::service::flows_route_service::access_policy;

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;

/// Loads one Flow after authorization to view its owning System.
pub(crate) async fn get_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<Flow, ApiError> {
    let flow = load_persisted_flow(state, flow_id)?;
    require_flow_action(
        state,
        headers,
        &flow,
        access_policy::SystemAction::ViewSystem,
    )
    .await?;
    Ok(flow)
}

/// Validates, authorizes, and persists an update to one Flow.
pub(crate) async fn update_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    request: UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    let flow = flow_for_update_request(load_persisted_flow(state, flow_id)?, &request)?;
    require_flow_action(state, headers, &flow, access_policy::SystemAction::EditFlow).await?;
    let mut db = state.lock_db()?;
    save_flow(&mut db, &flow)?;
    Ok(flow)
}

/// Authorizes and deletes one flow when no persisted entity still references it.
pub(crate) async fn delete_flow_by_id(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<bool, ApiError> {
    let flow = load_persisted_flow(state, flow_id)?;
    require_flow_action(state, headers, &flow, access_policy::SystemAction::EditFlow).await?;
    ensure_flow_is_unreferenced(state, flow_id)?;
    let mut db = state.lock_db()?;
    delete_persisted_flow(&mut db, flow_id)
}

fn load_persisted_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    let mut db = state.lock_db()?;
    load_flow(&mut db, flow_id)?.ok_or(ApiError::NotFound)
}

async fn require_flow_action(
    state: &AppState,
    headers: &HeaderMap,
    flow: &Flow,
    action: access_policy::SystemAction,
) -> Result<(), ApiError> {
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(state, headers, system_id, action).await
}

pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    if request.name.trim().is_empty() || request.goal.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "name and goal are required".to_string(),
        ));
    }
    flow.name = request.name.trim().to_string();
    flow.goal = request.goal.trim().to_string();
    Ok(flow)
}

fn ensure_flow_is_unreferenced(state: &AppState, flow_id: &str) -> Result<(), ApiError> {
    let mut db = state.lock_db()?;
    if load_runs(&mut db)?
        .iter()
        .any(|stored| stored.run.flow_id == flow_id)
    {
        return Err(ApiError::BadRequest(
            "flow cannot be deleted while runs still reference it".to_string(),
        ));
    }
    if load_schedules(&mut db)?
        .iter()
        .any(|schedule| schedule.flow_id == flow_id)
    {
        return Err(ApiError::BadRequest(
            "flow cannot be deleted while schedules still reference it".to_string(),
        ));
    }
    if load_validations(&mut db)?
        .iter()
        .any(|validation| validation.flow_ids.iter().any(|id| id == flow_id))
    {
        return Err(ApiError::BadRequest(
            "flow cannot be deleted while validations still reference it".to_string(),
        ));
    }
    Ok(())
}
