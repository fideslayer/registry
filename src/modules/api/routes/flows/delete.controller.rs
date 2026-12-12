use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
};

use super::{ApiError, AppState, Arc, State};
use crate::modules::api::service::flows_delete_service::delete_flow as delete_flow_service;

/// Deletes one persisted Flow after authorization for its owning System.
#[utoipa::path(
    delete,
    path = "/api/v1/flows/{flow_id}",
    tag = "flows",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 204, description = "Flow deleted"),
        (status = 400, description = "Flow is still referenced by a Run or Run Suite"),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn delete_flow(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    delete_flow_service(&state, &headers, &flow_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
