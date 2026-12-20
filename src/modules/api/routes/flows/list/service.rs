use axum::http::HeaderMap;

use super::{can_view_system, load_flows, ApiError, AppState, Flow};

/// Lists only the flows that the request principal can view.
pub(crate) async fn list_visible_flows(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Flow>, ApiError> {
    crate::modules::api::service::reject_invalid_scoped_token(headers, &state.client).await?;
    let flows = state.with_db(load_flows)?;
    let mut visible = Vec::new();
    for flow in flows {
        let Some(system_id) = flow.system_id.as_deref() else {
            continue;
        };
        if can_view_system(state, headers, system_id).await? {
            visible.push(flow);
        }
    }
    Ok(visible)
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
