use axum::http::HeaderMap;

use super::{load_system, load_systems, System};
use crate::modules::api::service::{
    can_view_system, flows_route_service::access_policy::SystemAction, normalized_system_id,
    require_system_action, ApiError, AppState,
};

/// Lists persisted Systems visible to the authenticated principal, optionally scoped to a workspace.
pub(crate) async fn list_visible_systems(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: Option<&str>,
) -> Result<Vec<System>, ApiError> {
    let systems = load_systems(state)?;
    let mut visible = Vec::new();
    for system in systems {
        if workspace_id.is_some_and(|workspace_id| workspace_id != system.workspace_id) {
            continue;
        }
        if can_view_system(state, headers, &system.id).await? {
            visible.push(system);
        }
    }
    Ok(visible)
}

/// Loads one persisted System after authorization to view it.
pub(crate) async fn get_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<System, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    load_system(state, &system_id)?.ok_or(ApiError::NO_SYSTEM)
}
