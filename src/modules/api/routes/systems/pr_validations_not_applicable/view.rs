//! Reads the "not applicable" reason of one pull request commit for the web app.
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};

use super::head_sha::valid_head_sha;
use super::record_repositories::commit_reason;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, systems_service::load_system,
    normalized_system_id, require_system_action, ApiError, AppState,
};

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the pull request commit.
pub(crate) struct NotApplicableViewQuery {
    /// GitHub numeric repository identifier. Required when more than one linked repository has a record for this pull request commit.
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
        (status = 400, description = "Invalid System identifier or commit, or more than one linked repository has a record that counts for this pull request commit and `repository_id` is missing"),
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
    let result = read_reason(&state, &headers, &system_id, &query).await;
    if let Err(error) = &result {
        log_refusal(error);
    }
    result
}

/// Checks the caller and the request, then reads the reason of the commit.
async fn read_reason(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    query: &NotApplicableViewQuery,
) -> Result<Json<NotApplicableView>, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    let sha = query.sha.trim().to_string();
    if !valid_head_sha(&sha) {
        return Err(ApiError::BadRequest(
            "sha must be 40 lowercase hexadecimal characters".to_string(),
        ));
    }
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    let reason = commit_reason(state, &system, query, &sha)?;
    Ok(Json(NotApplicableView {
        pr_number: query.pr_number,
        head_sha: sha,
        reason,
    }))
}

/// Logs a refused read at INFO. A server failure is logged at ERROR when its response is built,
/// so it is not logged again here.
fn log_refusal(error: &ApiError) {
    if !error.status_code().is_server_error() {
        tracing::info!(cause = %error, "not-applicable read refused");
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "view_log_tests.rs"]
mod view_log_tests;

#[cfg(test)]
#[path = "several_repositories_tests.rs"]
mod several_repositories_tests;

#[cfg(test)]
#[path = "many_repositories_tests.rs"]
mod many_repositories_tests;
