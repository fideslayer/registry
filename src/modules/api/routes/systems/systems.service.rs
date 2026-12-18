use std::sync::Arc;

use axum::http::HeaderMap;

#[path = "pr_republish/republish.rs"]
/// Republishes open pull request checks after a PR gate setting changes.
pub(crate) mod pr_republish;
#[path = "systems.pr_validations.rs"]
/// Provides the GitHub Action pull request validation verdict.
pub(crate) mod pr_validations;
/// Provides System-to-GitHub repository links.
#[path = "systems.github_repository.rs"]
pub(crate) mod system_github_repository;
use super::systems_route::{CreateSystemRequest, System, UpdateSystemRequest};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id,
    require_system_action, require_workspace_membership, ApiError, AppState,
};
pub(crate) use crate::modules::api::service::{systems_create::*, systems_repository::*};

#[path = "systems.service.read.rs"]
/// Reads Systems for listing and lookup.
mod read;
pub(crate) use read::{get_system, list_visible_systems};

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
    state: &Arc<AppState>,
    headers: &HeaderMap,
    system_id: &str,
    request: UpdateSystemRequest,
) -> Result<System, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let name = required_system_name(&request.name)?;
    let scope = request.validated_approval_scope()?;
    let before = load_system(state, &system_id)?;
    let updated = update_system_name_and_gate(
        state,
        &system_id,
        &name,
        request.pr_gate_approval,
        scope,
        request.pr_gate_enforcement,
    )?
    .ok_or(ApiError::NotFound)?;
    if let Some(before) = before {
        pr_republish::republish_after_change(state, &system_id, &before, &updated);
    }
    Ok(updated)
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
