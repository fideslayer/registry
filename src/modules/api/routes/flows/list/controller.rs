use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, Flow, Json, State};
use crate::modules::api::service::flows_list_service::list_visible_flows;

/// Lists flows visible to the request principal.
#[utoipa::path(
    get,
    path = "/api/v1/flows",
    responses((status = 200, description = "Visible flows", body = [Flow]))
)]
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Flow>>, ApiError> {
    Ok(Json(list_visible_flows(&state, &headers).await?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
