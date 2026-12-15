//! Records "not applicable" for one pull request head commit. The workspace switch and the
//! System's edit access decide who may record it. The record is stored per commit.
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap},
    Json,
};

use super::not_applicable_types::checked_request;
use super::not_applicable_store::{publish, store};
use super::not_applicable_types::{NotApplicableRecord, NotApplicableRequest};
use crate::modules::api::clock::now_rfc3339;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction,
    github_app_auth::github_app_config,
    normalized_system_id,
    require_system_action,
    settings_route::validation_store::load_switch,
    systems_service::{load_system, system_github_repository::load_link},
    system_access::verified_gateway_principal,
    user_management::authenticated_principal,
    ApiError, AppState,
};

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
