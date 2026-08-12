use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
};

use super::{ApiError, AppState, Arc, Flow, Json, State, UpdateFlowRequest};
use crate::modules::api::service::flows_update_service::{
    delete_flow_by_id as delete_flow_service, get_flow as get_flow_service,
    update_flow as update_flow_service,
};

/// Utoipa-derived `OpenAPI` contract for the persisted Flow update endpoint.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(get_flow, update_flow, delete_flow),
    components(schemas(Flow, UpdateFlowRequest))
)]
pub(crate) struct FlowUpdateOpenApi;

/// Reads one persisted Flow after authorization for its owning System.
#[utoipa::path(
    get,
    path = "/api/v1/flows/{flow_id}",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 200, description = "Persisted Flow", body = Flow),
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

/// Updates one persisted Flow after authorization for its owning System.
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

/// Deletes one persisted Flow after authorization for its owning System.
#[utoipa::path(
    delete,
    path = "/api/v1/flows/{flow_id}",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 204, description = "Deleted Flow"),
        (status = 400, description = "Flow is still referenced"),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn delete_flow(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    if !delete_flow_service(&state, &headers, &flow_id).await? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
