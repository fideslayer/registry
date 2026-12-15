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
        load_system, system_github_repository::load_link,
    },
    normalized_system_id, require_system_action, ApiError, AppState,
};

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the pull request commit.
pub(crate) struct NotApplicableViewQuery {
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

/// Reads the "not applicable" reason for one commit of the System's linked repository.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/pr-validations/not-applicable",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        NotApplicableViewQuery
    ),
    responses(
        (status = 200, description = "Recorded reason", body = NotApplicableView),
        (status = 400, description = "Invalid System identifier or commit"),
        (status = 404, description = "No not-applicable record passes this commit")
    )
)]
#[tracing::instrument(err, skip(state, headers))]
pub(crate) async fn get_not_applicable(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    Query(query): Query<NotApplicableViewQuery>,
    headers: HeaderMap,
) -> Result<Json<NotApplicableView>, ApiError> {
    let view = read_not_applicable(&state, &headers, &system_id, query.pr_number, &query.sha).await?;
    Ok(Json(view))
}

#[path = "not_applicable/view.service.rs"]
/// Reads the recorded "not applicable" reason with the REST rules.
mod view_service;
pub(crate) use view_service::read_not_applicable;

#[cfg(test)]
#[path = "systems.pr_validations.not_applicable_view_tests.rs"]
mod tests;
