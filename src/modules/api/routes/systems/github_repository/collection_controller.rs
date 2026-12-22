//! HTTP handlers for the GitHub repositories of one System.
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use super::{service, SystemGithubRepository};
use crate::modules::api::service::{ApiError, AppState};

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
/// Request body that links a System to the GitHub repository in the path.
pub(crate) struct PutSystemGithubRepositoryRequest {
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
}

/// Lists the GitHub repositories linked to one System, sorted by repository name.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/github-repositories",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 200, description = "Linked GitHub repositories; empty when none is linked", body = Vec<SystemGithubRepository>),
        (status = 400, description = "Invalid System identifier")
    )
)]
pub(crate) async fn list_system_github_repositories(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemGithubRepository>>, ApiError> {
    Ok(Json(service::list(&state, &headers, &system_id).await?))
}

/// Links one System to a GitHub repository, or updates the name of that link. Other links stay.
#[utoipa::path(
    put,
    path = "/api/v1/systems/{system_id}/github-repositories/{repository_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("repository_id" = String, Path, description = "GitHub numeric repository identifier, for example `123456`")
    ),
    request_body = PutSystemGithubRepositoryRequest,
    responses(
        (status = 200, description = "Linked GitHub repository", body = SystemGithubRepository),
        (status = 400, description = "Invalid repository identity")
    )
)]
pub(crate) async fn put_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path((system_id, repository_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<PutSystemGithubRepositoryRequest>,
) -> Result<Json<SystemGithubRepository>, ApiError> {
    let repository = &request.repository;
    Ok(Json(
        service::add(&state, &headers, &system_id, &repository_id, repository).await?,
    ))
}

/// Removes the link between one System and one GitHub repository. Other links stay.
#[utoipa::path(
    delete,
    path = "/api/v1/systems/{system_id}/github-repositories/{repository_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("repository_id" = String, Path, description = "GitHub numeric repository identifier, for example `123456`")
    ),
    responses(
        (status = 204, description = "GitHub repository link removed"),
        (status = 404, description = "This GitHub repository is not linked")
    )
)]
pub(crate) async fn delete_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path((system_id, repository_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    service::remove(&state, &headers, &system_id, &repository_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
