use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use super::{service, SystemGithubRepository};
use crate::modules::api::service::{ApiError, AppState};

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
/// Request body that links a System to a GitHub repository.
pub(crate) struct LinkSystemGithubRepositoryRequest {
    /// GitHub numeric repository identifier as a string, for example `"123456"`.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
}

/// Reads the GitHub repository linked to one System.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/github-repository",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 200, description = "Linked GitHub repository", body = SystemGithubRepository),
        (status = 404, description = "No GitHub repository is linked"),
        (status = 409, description = "The System links to more than one GitHub repository")
    )
)]
pub(crate) async fn get_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<SystemGithubRepository>, ApiError> {
    Ok(Json(service::get_link(&state, &headers, &system_id).await?))
}

/// Links one System to a GitHub repository, replacing its previous link.
#[utoipa::path(
    put,
    path = "/api/v1/systems/{system_id}/github-repository",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = LinkSystemGithubRepositoryRequest,
    responses(
        (status = 200, description = "Linked GitHub repository", body = SystemGithubRepository),
        (status = 400, description = "Invalid repository identity"),
        (status = 409, description = "The System links to more than one GitHub repository")
    )
)]
pub(crate) async fn link_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<LinkSystemGithubRepositoryRequest>,
) -> Result<Json<SystemGithubRepository>, ApiError> {
    Ok(Json(
        service::link(&state, &headers, &system_id, request).await?,
    ))
}

/// Removes the GitHub repository link from one System.
#[utoipa::path(
    delete,
    path = "/api/v1/systems/{system_id}/github-repository",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 204, description = "GitHub repository link removed"),
        (status = 404, description = "No GitHub repository is linked"),
        (status = 409, description = "The System links to more than one GitHub repository")
    )
)]
pub(crate) async fn unlink_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    service::unlink(&state, &headers, &system_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
