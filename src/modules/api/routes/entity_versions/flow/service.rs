use axum::http::HeaderMap;

use super::{
    create::create_version,
    types::{EntityVersion, VersionedEntityType},
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::{
    load_entity_versions, load_flow, require_system_action, ApiError, AppState,
};

/// Creates an explicit immutable version of the current Flow state.
pub(crate) async fn create_flow_version(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<EntityVersion, ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(state, headers, system_id, SystemAction::EditFlow).await?;
    create_version(
        state,
        VersionedEntityType::Flow,
        flow_id,
        serde_json::to_value(flow)?,
    )
}

/// Lists explicit immutable versions for one Flow after view authorization.
pub(crate) async fn list_flow_versions(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
) -> Result<Vec<EntityVersion>, ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    state.with_db(|db| load_entity_versions(db, VersionedEntityType::Flow, flow_id))
}
