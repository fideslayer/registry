use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::{service, GithubRepositoryLookup};
use crate::modules::api::service::{github_app_auth::github_app_config, ApiError, AppState};

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the repository to look up.
pub(crate) struct LookupGithubRepositoryQuery {
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
}

/// Reads the numeric id and full name of a GitHub repository that the App can read.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/github-repository/lookup",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        LookupGithubRepositoryQuery
    ),
    responses(
        (status = 200, description = "Repository the App can read", body = GithubRepositoryLookup),
        (status = 400, description = "Invalid repository name"),
        (status = 404, description = "Repository not found, not linked in this workspace, or the GitHub App is not installed on it"),
        (status = 500, description = "The GitHub App key is unusable"),
        (status = 503, description = "GitHub App is off"),
        (status = 502, description = "GitHub did not answer the lookup")
    )
)]
pub(crate) async fn lookup_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<LookupGithubRepositoryQuery>,
    headers: HeaderMap,
) -> Result<Json<GithubRepositoryLookup>, ApiError> {
    let app = github_app_config();
    Ok(Json(
        service::lookup(&state, &headers, &system_id, &query.repository, app).await?,
    ))
}
