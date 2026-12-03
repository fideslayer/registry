use axum::http::HeaderMap;

#[path = "systems.pr_validations.rs"]
/// Provides the GitHub Action pull request validation verdict.
pub(crate) mod pr_validations;
/// Provides System-to-GitHub repository links.
#[path = "systems.github_repository.rs"]
pub(crate) mod system_github_repository;
use super::systems_route::{CreateSystemRequest, PrGateApproval, System, UpdateSystemRequest};
use crate::modules::api::service::{
    can_view_system, flows_route_service::access_policy::SystemAction, normalized_system_id,
    require_system_action, require_workspace_membership, ApiError, AppState,
};
pub(crate) use crate::modules::api::service::{systems_create::*, systems_repository::*};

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
    load_system(state, &system_id)?.ok_or(ApiError::NotFound)
}

/// Validates, authorizes, and persists a newly created System.
pub(crate) async fn create_system(
    state: &AppState,
    headers: &HeaderMap,
    request: CreateSystemRequest,
) -> Result<System, ApiError> {
    let system = system_for_create_request(&request)?;
    require_workspace_membership(state, headers, &system.workspace_id).await?;
    if let Some(existing) =
        load_system_by_workspace_and_name(state, &system.workspace_id, &system.name)?
    {
        return Ok(existing);
    }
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
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    if matches!(request.pr_gate_approval, Some(PrGateApproval::HumanReview)) {
        // shortcut: no reviewer identity until Auth Service returns the principal kind (#290).
        return Err(ApiError::UnprocessableEntity(
            "human_review needs reviewer identity, see #290".to_string(),
        ));
    }
    update_system_name_and_gate(state, &system_id, &name, request.pr_gate_approval)?
        .ok_or(ApiError::NotFound)
}

/// Authorizes and soft-deletes an active System, retaining dependent audit records.
pub(crate) async fn delete_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::DeleteSystem).await?;
    let deleted = delete_system_by_id(state, &system_id)?;
    if deleted {
        // A deleted System must not stay linked: the PR gate reads links directly.
        system_github_repository::delete_link(state, &system_id)?;
    }
    Ok(deleted)
}
