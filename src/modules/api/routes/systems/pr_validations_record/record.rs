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
    systems_service::{load_system, system_github_repository::load_requested_link},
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
        (status = 400, description = "Invalid pull request number, commit, reason, or `repository_id`, or `repository_id` is required for several linked repositories"),
        (status = 401, description = "Bearer token rejected"),
        (status = 403, description = "No edit access to the System"),
        (status = 404, description = "System not found"),
        (status = 409, description = "Not-applicable validation is off for the workspace, or the repository is not linked to the System")
    )
)]
pub(crate) async fn record_not_applicable(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<NotApplicableRequest>,
) -> Result<Json<NotApplicableRecord>, ApiError> {
    // Bearer callers are authenticated by Auth Service; the Gateway sends a signed identity instead.
    let recorded_by = if headers.contains_key(header::AUTHORIZATION) {
        authenticated_principal(&headers, &state.client, &state.settings.user_management)
            .await?
            .user_id
    } else {
        verified_gateway_principal(&state, &headers)?.user_id
    };
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::EditSystem).await?;
    let reason = checked_request(&request)?;
    let system = load_system(&state, &system_id)?.ok_or(ApiError::NotFound)?;
    let allowed = state.with_db(|db| load_switch(db, &system.workspace_id))?;
    if !allowed {
        let message = "not-applicable validation is off for this workspace; a workspace owner must turn it on";
        return Err(ApiError::Conflict(message.to_string()));
    }
    let link = load_requested_link(&state, &system_id, request.repository_id.as_deref())?
        .ok_or_else(|| {
            let message = request.repository_id.as_deref().map_or_else(
                || "the System has no linked GitHub repository".to_string(),
                |repository_id| {
                    format!("the GitHub repository {repository_id} is not linked to the System")
                },
            );
            ApiError::Conflict(message)
        })?;
    let mut record = NotApplicableRecord {
        repository: link.repository.clone(),
        pr_number: request.pr_number,
        head_sha: request.head_sha,
        reason,
        recorded_by,
        recorded_at: now_rfc3339(),
        check_updated: false,
    };
    state.with_db(|db| store(db, &link.repository_id, &system_id, &record))?;
    if let Some(app) = github_app_config() {
        publish(&state, app, &record, &link.repository_id, &system_id).await?;
        record.check_updated = true;
    }
    Ok(Json(record))
}

#[cfg(test)]
#[path = "tests.rs"]
pub(super) mod tests;
