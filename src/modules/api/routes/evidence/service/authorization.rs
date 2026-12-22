use axum::http::HeaderMap;

use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, load_flow, require_system_action,
    required_flow_system_id, ApiError, AppState, Arc, Flow,
};

/// Loads the evidence Run's Flow and authorizes report access for it.
pub(super) async fn authorize_evidence_access(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<Flow, ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    require_system_action(
        state,
        headers,
        required_flow_system_id(&flow)?,
        SystemAction::ViewReport,
    )
    .await?;
    Ok(flow)
}
