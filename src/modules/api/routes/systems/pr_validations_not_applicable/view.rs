//! Reads the "not applicable" reason of one pull request commit for the web app.
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::head_sha::valid_head_sha;
use super::not_applicable_read::not_applicable_for;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction,
    systems_service::{
        load_system, system_github_repository::load_requested_link,
    },
    normalized_system_id, require_system_action, ApiError, AppState,
};

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the pull request commit.
pub(crate) struct NotApplicableViewQuery {
    /// GitHub numeric repository identifier. Required when the System links more than one repository.
    pub(crate) repository_id: Option<String>,
    /// Pull request number.
    pub(crate) pr_number: u64,
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) sha: String,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// The recorded reason that makes one pull request commit not applicable.
pub(crate) struct NotApplicableView {
    /// Pull request number.
    pub(crate) pr_number: u64,
    /// Pull request head commit.
    pub(crate) head_sha: String,
    /// Why no flow fits.
    pub(crate) reason: String,
}

/// Reads the "not applicable" reason for one commit of a repository linked to the System.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/pr-validations/not-applicable",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        NotApplicableViewQuery
    ),
    responses(
        (status = 200, description = "Recorded reason", body = NotApplicableView),
        (status = 400, description = "Invalid System identifier or commit, or `repository_id` is missing for a System with more than one linked repository"),
        (status = 404, description = "No not-applicable record passes this commit")
    )
)]
#[tracing::instrument(skip(state, headers))]
pub(crate) async fn get_not_applicable(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<NotApplicableViewQuery>,
    headers: HeaderMap,
) -> Result<Json<NotApplicableView>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    let sha = query.sha.trim().to_string();
    if !valid_head_sha(&sha) {
        return Err(ApiError::BadRequest(
            "sha must be 40 lowercase hexadecimal characters".to_string(),
        ));
    }
    let system = load_system(&state, &system_id)?.ok_or(ApiError::NO_SYSTEM)?;
    let link = load_requested_link(&state, &system_id, query.repository_id.as_deref())?
        .ok_or(ApiError::NO_REPOSITORY_LINK)?;
    let reason = not_applicable_for(&state, &system, &link.repository_id, Some(query.pr_number), &sha)?
        .ok_or(ApiError::NO_NOT_APPLICABLE_RECORD)?;
    Ok(Json(NotApplicableView {
        pr_number: query.pr_number,
        head_sha: sha,
        reason,
    }))
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "several_repositories_tests.rs"]
mod several_repositories_tests;
