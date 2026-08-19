use axum::{extract::Path, http::HeaderMap};

use super::{ApiError, AppState, Arc, Flow, Json, State};
use crate::modules::api::service::flows_get_service::get_flow as get_flow_service;

/// Reads one persisted Flow after authorization for its owning System.
#[utoipa::path(
    get,
    path = "/api/v1/flows/{flow_id}",
    tag = "flows",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 200, description = "Flow", body = Flow),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn get_flow(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Flow>, ApiError> {
    Ok(Json(get_flow_service(&state, &headers, &flow_id).await?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
