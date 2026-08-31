use super::{
    ApiError, AppState, Arc, AxumPath, ExecuteRunRequest, HeaderMap, Json, Run, State,
};
use crate::modules::api::service::runs_lifecycle_service::execute_run as execute_run_service;

/// Records how an already-created Run will be handled.
///
/// Local-agent handling leaves the Run ready for the user to execute with their
/// own agent. Managed remote execution is reserved and currently unavailable.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/execute",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = ExecuteRunRequest,
    responses((status = 200, description = "Recorded local-agent handoff", body = Run),
        (status = 400, description = "Managed remote execution is unavailable"))
)]
pub(crate) async fn execute_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<ExecuteRunRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        execute_run_service(&state, &headers, run_id, request).await?,
    ))
}
