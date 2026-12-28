//! HTTP handlers for the GitHub repositories of one System.
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};

use super::{service, SystemGithubRepository};
use crate::modules::api::service::{
    systems_route::ApprovalScope, ApiError, AppState, ErrorResponse,
};

/// One gate value in a request.
#[derive(Debug, Default)]
pub(crate) enum GateValue<T> {
    /// The request does not name the value, so the stored value stays.
    #[default]
    Absent,
    /// The request sends `null`: the repository uses the value of the System.
    System,
    /// The repository has its own value.
    Own(T),
}

/// Reads a field that the request names. Serde uses the default, `Absent`, for a field that it does not name.
fn named_value<'de, D, T>(deserializer: D) -> Result<GateValue<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    let value: Option<T> = serde::Deserialize::deserialize(deserializer)?;
    Ok(value.map_or(GateValue::System, GateValue::Own))
}

impl<T> GateValue<T> {
    /// True when the request names the value, also with `null`.
    pub(super) const fn is_named(&self) -> bool {
        !matches!(self, Self::Absent)
    }

    /// Gives the value of the repository itself, when the request has one.
    pub(super) fn own(self) -> Option<T> {
        match self {
            Self::Own(value) => Some(value),
            Self::Absent | Self::System => None,
        }
    }
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
/// Request body that links a System to the GitHub repository in the path.
pub(crate) struct PutSystemGithubRepositoryRequest {
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
    /// PR gate enforcement of this repository. `false` approves every pull request without a run.
    /// An absent field keeps the stored value. `null` returns to the value of the System.
    #[serde(default, deserialize_with = "named_value")]
    #[schema(value_type = Option<bool>)]
    pub(crate) pr_gate_enforcement: GateValue<bool>,
    /// Approval scope of this repository. An absent field keeps the stored value. `null` returns to
    /// the value of the System.
    #[serde(default, deserialize_with = "named_value")]
    #[schema(value_type = Option<ApprovalScope>)]
    pub(crate) approval_scope: GateValue<String>,
}

/// Lists the GitHub repositories linked to one System, sorted by repository name.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/github-repositories",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses(
        (status = 200, description = "Linked GitHub repositories; empty when none is linked", body = Vec<SystemGithubRepository>),
        (status = 401, description = "Bearer token missing or rejected", body = ErrorResponse),
        (status = 403, description = "No access to this System, or no System has this identifier", body = ErrorResponse),
        (status = 400, description = "Invalid System identifier", body = ErrorResponse)
    )
)]
pub(crate) async fn list_system_github_repositories(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemGithubRepository>>, ApiError> {
    Ok(Json(service::list(&state, &headers, &system_id).await?))
}

/// Links one System to a GitHub repository, or updates that link. One write saves the name and the
/// gate values that the request names. Other links stay.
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
        (status = 401, description = "Bearer token missing or rejected", body = ErrorResponse),
        (status = 403, description = "No access to this System, or no System has this identifier", body = ErrorResponse),
        (status = 400, description = "Invalid repository identity or approval scope", body = ErrorResponse)
    )
)]
pub(crate) async fn put_system_github_repository(
    State(state): State<Arc<AppState>>,
    Path((system_id, repository_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<PutSystemGithubRepositoryRequest>,
) -> Result<Json<SystemGithubRepository>, ApiError> {
    Ok(Json(
        service::add(&state, &headers, &system_id, &repository_id, request).await?,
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
        (status = 401, description = "Bearer token missing or rejected", body = ErrorResponse),
        (status = 400, description = "Invalid repository identity", body = ErrorResponse),
        (status = 403, description = "No access to this System, or no System has this identifier", body = ErrorResponse),
        (status = 404, description = "This GitHub repository is not linked", body = ErrorResponse)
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
