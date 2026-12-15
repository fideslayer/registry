//! Records "not applicable" for one pull request head commit. The workspace switch and the
//! System's edit access decide who may record it. The record is stored per commit.
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::not_applicable_types::{NotApplicableRecord, NotApplicableRequest};
use crate::modules::api::service::{ApiError, AppState};

/// Records that no `FidesLayer` flow applies to one pull request head commit.
/// Use this only after `list_flows` shows that no flow fits the pull request.
/// Needs the workspace switch on and edit access to the System.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/pr-validations/not-applicable",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = NotApplicableRequest,
    responses(
        (status = 200, description = "Recorded. `check_updated` tells whether the validation check is green.", body = NotApplicableRecord),
        (status = 400, description = "Invalid pull request number, commit, or reason"),
        (status = 401, description = "Bearer token rejected"),
        (status = 403, description = "No edit access to the System"),
        (status = 404, description = "System not found"),
        (status = 409, description = "Not-applicable validation is off for the workspace, or the System has no linked repository")
    )
)]
pub(crate) async fn record_not_applicable(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<NotApplicableRequest>,
) -> Result<Json<NotApplicableRecord>, ApiError> {
    Ok(Json(record_request(&state, &headers, &system_id, request).await?))
}

#[path = "not_applicable/record.service.rs"]
/// Records one "not applicable" decision with the REST rules.
mod record_service;
pub(crate) use record_service::record_request;

#[cfg(test)]
#[path = "systems.pr_validations.not_applicable_tests.rs"]
pub(super) mod tests;
