use axum::http::HeaderMap;

use super::{storage, LinkSystemGithubRepositoryRequest, SystemGithubRepository};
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
    if storage::delete_link(state, &system_id)? {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}

/// Accepts a positive decimal GitHub repository id without leading zeros.
fn valid_repository_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 20
        && !value.starts_with('0')
        && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// Accepts `owner/name` where owner is alphanumeric or hyphen and name uses GitHub's characters.
fn valid_repository_name(value: &str) -> bool {
    let Some((owner, name)) = value.split_once('/') else {
        return false;
    };
    (1..=39).contains(&owner.len())
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && (1..=100).contains(&name.len())
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
