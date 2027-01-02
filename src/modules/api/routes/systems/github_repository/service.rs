use std::sync::Arc;

use axum::http::HeaderMap;

use super::{
    check_repository_id, load_links, load_workspace_links_by_name,
    lookup_linked_repository, storage, valid_repository_name, GithubRepositoryLookup,
    LinkSystemGithubRepositoryRequest, PutSystemGithubRepositoryRequest, SystemGithubRepository,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction,
    github_app_auth::GithubAppConfig,
    normalized_system_id, require_system_action,
    systems_route::ApprovalScope,
    systems_service::{load_system, pr_republish::republish_link_after_change},
    ApiError, AppState,
};

/// Reads a repository's numeric id and full name through the App for an authorized System.
/// Tenant gate: only a repository that a System of the caller's own workspace links is looked up.
/// Any other repository, including one that another tenant links, gets the shared not-found answer
/// and no GitHub call is made for it, so no other tenant's repository is confirmed.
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
    let links = load_workspace_links_by_name(state, &system_id, repository)?;
    let link = links.first().ok_or(ApiError::RepositoryNotAvailable)?;
    if links.iter().any(|other| other.repository_id != link.repository_id) {
        return Err(ApiError::GithubLookupFailed(
            "workspace links name the repository with different ids".to_string(),
        ));
    }
    let repository_id = link.repository_id.parse::<u64>().map_err(|_parse_error| {
        ApiError::GithubLookupFailed("stored repository id is not numeric".to_string())
    })?;
    lookup_linked_repository(&state.client, app, repository, repository_id).await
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
    check_repository_id(repository_id)?;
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

/// Adds or updates one GitHub repository link of an authorized System. A new link or a change of the
/// gate values publishes the checks of the open pull requests of this repository again.
pub(super) async fn add(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    system_id: &str,
    repository_id: &str,
    request: PutSystemGithubRepositoryRequest,
) -> Result<SystemGithubRepository, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let repository_id = repository_id.trim();
    let repository = request.repository.trim();
    check_identity(repository_id, repository)?;
    let named = [
        ("repository", true),
        (
            "pr_gate_enforcement",
            request.pr_gate_enforcement.is_named(),
        ),
        ("dismiss_stale_approvals", request.approval_scope.is_named()),
    ];
    let scope = request.approval_scope.own();
    let link = SystemGithubRepository {
        system_id: system_id.clone(),
        repository_id: repository_id.into(),
        repository: repository.into(),
        pr_gate_enforcement: request.pr_gate_enforcement.own(),
        approval_scope: scope.as_deref().map(ApprovalScope::parse).transpose()?,
    };
    let updated: Vec<&str> = named
        .iter()
        .filter(|(_, is_named)| *is_named)
        .map(|(name, _)| *name)
        .collect();
    let (before, saved) = storage::add_link(state, &link, &updated)?;
    // Only an existing link needs its System to compare the gate values; a new link always counts.
    let system = if before.is_some() {
        Some(load_system(state, &system_id)?.ok_or(ApiError::NotFound)?)
    } else {
        None
    };
    republish_link_after_change(state, system.as_ref(), before.as_ref(), &saved);
    Ok(saved)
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
    let repository_id = repository_id.trim();
    check_repository_id(repository_id)?;
    if storage::delete_repository_link(state, &system_id, repository_id)? {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}
