use axum::http::HeaderMap;

use super::{
    load_links, storage, valid_repository_id, valid_repository_name, LinkSystemGithubRepositoryRequest,
    SystemGithubRepository,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id, require_system_action,
    ApiError, AppState,
};

/// Reads the GitHub repository linked to an authorized System.
pub(super) async fn get_link(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<SystemGithubRepository, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    storage::load_link(state, &system_id)?.ok_or(ApiError::NotFound)
}

/// Replaces the GitHub repository link of an authorized System.
pub(super) async fn link(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    request: LinkSystemGithubRepositoryRequest,
) -> Result<SystemGithubRepository, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let repository_id = request.repository_id.trim();
    let repository = request.repository.trim();
    check_identity(repository_id, repository)?;
    storage::save_link(state, &system_id, repository_id, repository)
}

/// Removes the GitHub repository link of an authorized System.
pub(super) async fn unlink(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<(), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    if storage::delete_only_link(state, &system_id)? {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}

/// Refuses a repository id or name that GitHub does not use.
fn check_identity(repository_id: &str, repository: &str) -> Result<(), ApiError> {
    if !valid_repository_id(repository_id) {
        return Err(ApiError::BadRequest(
            "repository_id must be a GitHub numeric id without leading zeros".to_string(),
        ));
    }
    if !valid_repository_name(repository) {
        return Err(ApiError::BadRequest(
            "repository must be a GitHub full name in owner/name form".to_string(),
        ));
    }
    Ok(())
}

/// Lists the GitHub repositories linked to an authorized System.
pub(super) async fn list(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    load_links(state, &system_id)
}

/// Adds or renames one GitHub repository link of an authorized System.
pub(super) async fn add(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    repository_id: &str,
    repository: &str,
) -> Result<SystemGithubRepository, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let repository = repository.trim();
    check_identity(repository_id, repository)?;
    storage::add_link(state, &system_id, repository_id, repository)
}

/// Removes one GitHub repository link of an authorized System.
pub(super) async fn remove(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    repository_id: &str,
) -> Result<(), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    if storage::delete_repository_link(state, &system_id, repository_id)? {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}
