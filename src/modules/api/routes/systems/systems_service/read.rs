use axum::http::HeaderMap;

use super::{load_system, load_systems, System};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id, require_system_action,
    viewable_system_ids, ApiError, AppState,
};

/// Lists persisted Systems visible to the authenticated principal, optionally scoped to a workspace.
pub(crate) async fn list_visible_systems(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: Option<&str>,
) -> Result<Vec<System>, ApiError> {
    let mut systems = load_systems(state)?;
    systems.retain(|system| workspace_id.is_none_or(|wanted| wanted == system.workspace_id));
    let system_ids = systems.iter().map(|system| system.id.as_str());
    let viewable = viewable_system_ids(state, headers, system_ids).await?;
    systems.retain(|system| viewable.contains(&system.id));
    Ok(systems)
}

/// Loads one persisted System after authorization to view it.
pub(crate) async fn get_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<System, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    load_system(state, &system_id)?.ok_or(ApiError::NotFound)
}
