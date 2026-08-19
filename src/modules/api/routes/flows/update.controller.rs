use axum::{extract::Path, http::HeaderMap};

use super::{ApiError, AppState, Arc, Flow, Json, State, UpdateFlowRequest};
use crate::modules::api::service::flows_update_service::{
    get_flow as get_flow_service, update_flow as update_flow_service,
};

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

/// Updates one persisted standalone or composite Flow after authorization for its owning System.
///
/// A `/flow-name` string in `skill` calls the Flow named `flow-name` in textual order before the
/// next instruction. The reference is a Flow-composition token, not a URL; target-specific access
/// instructions belong to the selected Registry-owned Environment.
#[utoipa::path(
    put,
    path = "/api/v1/flows/{flow_id}",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    request_body = UpdateFlowRequest,
    responses(
        (status = 200, description = "Updated Flow", body = Flow),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn update_flow(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    Ok(Json(
        update_flow_service(&state, &headers, &flow_id, request).await?,
    ))
}
