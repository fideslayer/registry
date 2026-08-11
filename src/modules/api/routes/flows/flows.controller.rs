use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, CreateFlowRequest, Flow, Json, State};
use crate::modules::api::service::flows_route_service::{
    create_flow as create_flow_service, list_visible_flows,
};

/// List flows operation for the product API server.
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Flow>>, ApiError> {
    Ok(Json(list_visible_flows(&state, &headers).await?))
}

/// Create flow operation for the product API server.
pub(crate) async fn create_flow(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    Ok(Json(create_flow_service(&state, &headers, request).await?))
}
