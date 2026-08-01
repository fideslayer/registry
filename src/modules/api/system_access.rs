use axum::http::HeaderMap;

use super::{
    authenticated_principal, authorize_system_member, load_runs, ApiError, AppState, Flow, Run,
    StoredRun,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

pub(crate) async fn require_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let db = state.lock_db()?;
    if authorize_system_member(&db, system_id, &principal.user_id, action)? {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

pub(crate) async fn can_view_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let db = state.lock_db()?;
    authorize_system_member(&db, system_id, &principal.user_id, SystemAction::ViewSystem)
}

pub(crate) fn required_flow_system_id(flow: &Flow) -> Result<&str, ApiError> {
    flow.system_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::BadRequest("flow.system_id is required".to_string()))
}

pub(crate) fn normalized_system_id(value: &str) -> Result<String, ApiError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ApiError::BadRequest("system_id is required".to_string()));
    }
    Ok(trimmed.to_string())
}

pub(crate) fn run_belongs_to_viewable_system(run: &Run, flows: &[Flow]) -> Option<String> {
    flows
        .iter()
        .find(|flow| flow.id == run.flow_id)
        .and_then(|flow| flow.system_id.clone())
}

pub(crate) fn load_runs_with_flows(
    state: &AppState,
) -> Result<(Vec<StoredRun>, Vec<Flow>), ApiError> {
    let db = state.lock_db()?;
    Ok((load_runs(&db)?, super::load_flows(&db)?))
}
