use axum::http::HeaderMap;

use super::{
    lookup_repository, storage, valid_repository_id, valid_repository_name,
    GithubRepositoryLookup, LinkSystemGithubRepositoryRequest, SystemGithubRepository,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, github_app_auth::GithubAppConfig,
    normalized_system_id, require_system_action, ApiError, AppState,
};

/// Reads a repository's numeric id and full name through the App for an authorized System.
pub(super) async fn lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    repository: &str,
    app: Option<&GithubAppConfig>,
) -> Result<GithubRepositoryLookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    let repository = repository.trim();
    if !valid_repository_name(repository) {
        return Err(ApiError::BadRequest(
            "repository must be a GitHub full name in owner/name form".to_string(),
        ));
    }
    lookup_repository(&state.client, app, repository).await
}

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
