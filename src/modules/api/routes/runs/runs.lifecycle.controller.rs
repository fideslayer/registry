use axum::body::Bytes;
use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateRunForFlowRequest, ExecuteRunRequest, Json,
    ReviewRequest, Run, State, StopRequest,
};
use crate::modules::api::service::runs_lifecycle_service::{
    archive_run as archive_run_service, create_manual_run_for_flow as create_run_for_flow_service,
    execute_run as execute_run_service, review_run as review_run_service,
    stop_run as stop_run_service, unarchive_run as unarchive_run_service,
};

/// Creates a ready manual Run for a Flow after parsing the optional request body.
#[utoipa::path(
    post,
    path = "/api/v1/flows/{flow_id}/runs",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    request_body = Option<CreateRunForFlowRequest>,
    responses((status = 200, description = "Created ready manual Run", body = Run))
)]
pub(crate) async fn create_run_for_flow(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Run>, ApiError> {
    let request = if body.is_empty() {
        None
    } else {
        Some(
            serde_json::from_slice::<CreateRunForFlowRequest>(&body).map_err(|error| {
                ApiError::BadRequest(format!("invalid create-run-for-flow request: {error}"))
            })?,
        )
    };
    Ok(Json(
        create_run_for_flow_service(&state, &headers, flow_id, request).await?,
    ))
}

/// Starts a Run using its selected execution target.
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

/// Records a review decision for a run.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/review",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = ReviewRequest,
    responses((status = 200, description = "Reviewed run", body = Run))
)]
pub(crate) async fn review_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        review_run_service(&state, &headers, run_id, request).await?,
    ))
}

/// Archives a run.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/archive",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses((status = 200, description = "Archived run", body = Run))
)]
pub(crate) async fn archive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(archive_run_service(&state, &headers, run_id).await?))
}

/// Restores an archived run.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/unarchive",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses((status = 200, description = "Unarchived run", body = Run))
)]
pub(crate) async fn unarchive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(unarchive_run_service(&state, &headers, run_id).await?))
}
