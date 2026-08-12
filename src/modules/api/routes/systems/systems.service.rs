use axum::http::{header, HeaderMap};

use super::systems_route::{CreateSystemRequest, System, UpdateSystemRequest};
use crate::modules::api::service::{
    bearer_token, can_view_system, flows_route_service::access_policy::SystemAction,
    require_system_action, require_workspace_membership, ApiError, AppState,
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
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    load_system(state, system_id)?.ok_or(ApiError::NotFound)
}

/// Validates, authorizes, and persists a newly created System.
pub(crate) async fn create_system(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateSystemRequest,
) -> Result<System, ApiError> {
    let system = system_for_create_request(&request)?;
    require_workspace_membership(state, headers, &system.workspace_id).await?;
    grant_creator_owner(state, headers, &system).await?;
    save_system(state, &system)?;
    Ok(system)
}

/// Validates, authorizes, and updates a persisted System.
pub(crate) async fn update_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    request: UpdateSystemRequest,
) -> Result<System, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    update_system_name(state, system_id, &name)?.ok_or(ApiError::NotFound)
}

/// Authorizes and removes one persisted System, returning whether it existed.
pub(crate) async fn delete_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::DeleteSystem).await?;
    delete_system_by_id(state, system_id)
}

/// Constructs a normalized System from a create request before authorization and persistence.
pub(crate) fn system_for_create_request(request: &CreateSystemRequest) -> Result<System, ApiError> {
    let name = request.name.trim();
    let workspace_id = required_workspace_id(&request.workspace_id)?;
    Ok(System {
        id: system_id(name)?,
        name: name.to_string(),
        workspace_id,
    })
}

include!("systems.storage.rs");
