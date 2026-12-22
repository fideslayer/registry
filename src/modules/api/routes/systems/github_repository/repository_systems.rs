//! Lists the Systems that link to one GitHub repository, for a caller who can view them.
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::{load_links_by_repository_id, valid_repository_id};
use crate::modules::api::service::{
    can_view_system, systems_service::load_system, user_management::authenticated_principal,
    ApiError, AppState,
};

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// One System that links to a GitHub repository.
pub(crate) struct RepositorySystem {
    /// Registry System identifier.
    system_id: String,
    /// Registry System name.
    name: String,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// Systems that link to one GitHub repository and that the caller can view.
pub(crate) struct RepositorySystems {
    /// Visible Systems; empty when no visible System links to the repository.
    systems: Vec<RepositorySystem>,
}

/// Lists the Systems linked to one GitHub repository that the caller can view.
#[utoipa::path(
    get,
    path = "/api/v1/github-repositories/{repository_id}/systems",
    params(("repository_id" = String, Path, description = "GitHub numeric repository identifier, for example `123456`")),
    responses(
        (status = 200, description = "Viewable Systems linked to this GitHub repository; empty when none", body = RepositorySystems),
        (status = 400, description = "Invalid repository identifier"),
        (status = 401, description = "Unauthenticated")
    )
)]
pub(crate) async fn list_repository_systems(
    State(state): State<Arc<AppState>>,
    Path(repository_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<RepositorySystems>, ApiError> {
    Ok(Json(list(&state, &headers, &repository_id).await?))
}

/// Keeps the links the caller can view. A link on a hidden System never reveals that System.
async fn list(
    state: &AppState,
    headers: &HeaderMap,
    repository_id: &str,
) -> Result<RepositorySystems, ApiError> {
    if !valid_repository_id(repository_id) {
        return Err(ApiError::BadRequest(
            "repository_id must be a GitHub numeric id without leading zeros".to_string(),
        ));
    }
    authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let mut systems = Vec::new();
    for link in load_links_by_repository_id(state, repository_id)? {
        if !can_view_system(state, headers, &link.system_id).await? {
            continue;
        }
        if let Some(system) = load_system(state, &link.system_id)? {
            systems.push(RepositorySystem {
                system_id: system.id,
                name: system.name,
            });
        }
    }
    systems.sort_by(|left, right| left.system_id.cmp(&right.system_id));
    Ok(RepositorySystems { systems })
}
