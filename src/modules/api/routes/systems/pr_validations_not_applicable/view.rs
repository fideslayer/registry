//! Reads the "not applicable" reason of one pull request commit for the web app.
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::head_sha::valid_head_sha;
use super::service::chosen_repository_id;
use super::RepositoryName;
use carried::carried_reason;
pub(crate) use super::not_applicable_types::{NotApplicableView, NotApplicableViewQuery};
use super::record_repositories::commit_reason;
use crate::modules::api::service::{
    github_app_auth::{github_app_config, GithubAppConfig},
    flows_route_service::access_policy::SystemAction, systems_service::load_system,
    normalized_system_id, require_system_action, ApiError, AppState,
};

#[path = "view/carried.rs"]
/// Reads the reason that the gate carries over.
mod carried;

/// A "not applicable" read query, with the repository name that the request may add.
pub(crate) struct AskedView<'request> {
    /// Commit and pull request of the request.
    query: &'request NotApplicableViewQuery,
    /// Linked repository name of the request, if any.
    name: Option<&'request str>,
}

impl<'request> From<&'request NotApplicableViewQuery> for AskedView<'request> {
    /// A read that names no repository.
    fn from(query: &'request NotApplicableViewQuery) -> Self {
        Self { query, name: None }
    }
}

impl<'request> From<(&'request NotApplicableViewQuery, &'request RepositoryName)> for AskedView<'request> {
    /// A read with the repository name of the request.
    fn from((query, named): (&'request NotApplicableViewQuery, &'request RepositoryName)) -> Self {
        Self {
            query,
            name: named.repository.as_deref(),
        }
    }
}

/// Reads the "not applicable" reason for one commit of a repository linked to the System.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/pr-validations/not-applicable",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        NotApplicableViewQuery,
        super::RepositoryName
    ),
    responses(
        (status = 200, description = "Recorded reason", body = NotApplicableView),
        (status = 400, description = "Invalid System identifier or commit, or more than one linked repository has a record that counts for this pull request commit and `repository_id` is missing"),
        (status = 404, description = "No not-applicable record passes this commit"),
        (status = 503, description = "GitHub could not be read to confirm the pull request head")
    )
)]
#[tracing::instrument(err(level = "info"), skip(state, headers, named))]
pub(crate) async fn get_not_applicable(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<NotApplicableViewQuery>,
    named: RepositoryName,
    headers: HeaderMap,
) -> Result<Json<NotApplicableView>, ApiError> {
    let app = github_app_config();
    read_reason(&state, &system_id, (&query, &named), &headers, app)
        .await
        .map(Json)
}

/// Verifies the caller, then reads the reason. `app` is the GitHub App that confirms the PR head.
pub(crate) async fn read_reason<'request>(
    state: &AppState,
    system_id: &str,
    asked: impl Into<AskedView<'request>>,
    headers: &HeaderMap,
    app: Option<&GithubAppConfig>,
) -> Result<NotApplicableView, ApiError> {
    let AskedView { query, name } = asked.into();
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    let query = NotApplicableViewQuery {
        repository_id: chosen_repository_id(
            state,
            &system_id,
            query.repository_id.as_deref(),
            name,
        )?,
        pr_number: query.pr_number,
        sha: query.sha.clone(),
    };
    let sha = query.sha.trim().to_string();
    if !valid_head_sha(&sha) {
        return Err(ApiError::BadRequest(
            "sha must be 40 lowercase hexadecimal characters".to_string(),
        ));
    }
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    let reason = match commit_reason(state, &system, &query, &sha) {
        // No record of this commit: the gate may carry an earlier one over.
        Err(ApiError::NotFound) => carried_reason(state, &system, &query, &sha, app).await?,
        own => own?,
    };
    Ok(NotApplicableView {
        pr_number: query.pr_number,
        head_sha: sha,
        reason,
    })
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "several_repositories_tests.rs"]
mod several_repositories_tests;

#[cfg(test)]
#[path = "many_repositories_tests.rs"]
mod many_repositories_tests;
