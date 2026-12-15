use axum::http::{header, HeaderMap};

use crate::modules::api::clock::now_rfc3339;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, github_app_auth::github_app_config,
    require_system_action, normalized_system_id, system_access::verified_gateway_principal,
    user_management::authenticated_principal, ApiError, AppState,
};
use crate::modules::api::service::systems_service::pr_validations::{
    not_applicable_store::{publish, store},
    not_applicable_types::{checked_request, NotApplicableRecord, NotApplicableRequest},
};
use crate::modules::api::service::systems_service::{
    load_system, system_github_repository::load_link,
};
use crate::modules::api::service::settings_route::validation_store::load_switch;

/// Records one "not applicable" decision for a pull request commit, with the REST rules.
pub(crate) async fn record_request(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    request: NotApplicableRequest,
) -> Result<NotApplicableRecord, ApiError> {
    // Bearer callers are authenticated by Auth Service; the Gateway sends a signed identity instead.
    let recorded_by = if headers.contains_key(header::AUTHORIZATION) {
        authenticated_principal(headers, &state.client, &state.settings.user_management)
            .await?
            .user_id
    } else {
        verified_gateway_principal(state, headers)?.user_id
    };
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::EditSystem).await?;
    let reason = checked_request(&request)?;
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    let allowed = state.with_db(|db| load_switch(db, &system.workspace_id))?;
    if !allowed {
        let message = "not-applicable validation is off for this workspace; a workspace owner must turn it on";
        return Err(ApiError::Conflict(message.to_string()));
    }
    let link = load_link(state, &system_id)?.ok_or_else(|| {
        ApiError::Conflict("the System has no linked GitHub repository".to_string())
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
        publish(state, app, &record, &link.repository_id, &system_id).await?;
        record.check_updated = true;
    }
    Ok(record)
}

