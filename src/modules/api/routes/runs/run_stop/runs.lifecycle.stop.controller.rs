use super::{ApiError, AppState, Arc, AxumPath, HeaderMap, Json, Run, State, StopRequest};
use crate::modules::api::service::runs_lifecycle_service::stop_run as stop_run_service;

/// Stops a run.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/stop",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = StopRequest,
    responses((status = 200, description = "Stopped run", body = Run))
)]
pub(crate) async fn stop_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(_request): Json<StopRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(stop_run_service(&state, &headers, run_id).await?))
}
