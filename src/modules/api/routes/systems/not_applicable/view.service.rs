use axum::http::HeaderMap;

use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id, require_system_action,
    ApiError, AppState,
};
use crate::modules::api::service::systems_service::{
    load_system, system_github_repository::load_link,
};
use crate::modules::api::service::systems_service::pr_validations::{
    head_sha::valid_head_sha, not_applicable_read::not_applicable_for,
    not_applicable_view::NotApplicableView,
};

/// Reads the recorded "not applicable" reason for one pull request commit.
pub(crate) async fn read_not_applicable(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    pr_number: u64,
    sha: &str,
) -> Result<NotApplicableView, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    let sha = sha.trim().to_string();
    if !valid_head_sha(&sha) {
        return Err(ApiError::BadRequest(
            "sha must be 40 lowercase hexadecimal characters".to_string(),
        ));
    }
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    let link = load_link(state, &system_id)?.ok_or(ApiError::NotFound)?;
    let reason = not_applicable_for(state, &system, &link.repository_id, Some(pr_number), &sha)?
        .ok_or(ApiError::NotFound)?;
    Ok(NotApplicableView {
        pr_number,
        head_sha: sha,
        reason,
    })
}

