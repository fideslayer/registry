use super::{
    ApiError, AppState, Arc, AxumPath, ExecuteRunRequest, HeaderMap, Json, Run, State,
};
use crate::modules::api::service::runs_lifecycle_service::execute_run as execute_run_service;

/// Starts an already-created Run through its selected execution target.
///
/// Local-agent handling leaves the Run ready for the user to execute with their
/// own agent. Remote execution launches the configured Runtime Agent Manager.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/execute",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = ExecuteRunRequest,
    responses((status = 200, description = "Recorded local-agent handoff or started managed remote execution", body = Run),
        (status = 400, description = "Run is not ready or execution configuration is invalid"))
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
