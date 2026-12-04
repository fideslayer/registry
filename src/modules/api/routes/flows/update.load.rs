use super::{load_flow, ApiError, AppState, Flow};

/// Loads a persisted Flow or translates its absence to the route-level error.
pub(super) fn load_persisted_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))
}