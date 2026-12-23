use axum::http::HeaderMap;

use super::{load_flows, viewable_system_ids, ApiError, AppState, Flow};

/// Lists only the flows that the request principal can view.
pub(crate) async fn list_visible_flows(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Flow>, ApiError> {
    crate::modules::api::service::reject_invalid_scoped_token(headers, &state.client).await?;
    let flows = state.with_db(load_flows)?;
    let system_ids = flows.iter().filter_map(|flow| flow.system_id.as_deref());
    let viewable = viewable_system_ids(state, headers, system_ids).await?;
    Ok(flows
        .into_iter()
        .filter(|flow| flow.system_id.as_deref().is_some_and(|id| viewable.contains(id)))
        .collect())
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
