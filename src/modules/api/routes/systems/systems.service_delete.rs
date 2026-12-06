use axum::http::HeaderMap;

use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id,
    require_system_action, systems_repository::delete_system_by_id, ApiError, AppState,
};
use super::system_github_repository;

/// Authorizes and soft-deletes an active System, retaining dependent audit records.
pub(crate) async fn delete_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::DeleteSystem).await?;
    let deleted = delete_system_by_id(state, &system_id)?;
    if deleted {
        // A deleted System must not stay linked: the PR gate reads links directly.
        system_github_repository::delete_link(state, &system_id)?;
    }
    Ok(deleted)
}
