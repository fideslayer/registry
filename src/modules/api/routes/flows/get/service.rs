use axum::http::HeaderMap;

use super::{load_flow, require_system_action, ApiError, AppState, Flow};
use crate::modules::api::service::flows_route_service::access_policy;

/// Loads one Flow after authorization to view its owning System.
pub(crate) async fn get_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<Flow, ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(
        state,
        headers,
        system_id,
        access_policy::SystemAction::ViewSystem,
    )
    .await?;
    Ok(flow)
}
