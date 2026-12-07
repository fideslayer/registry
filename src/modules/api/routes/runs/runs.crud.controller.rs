use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateRunRequest, Json, Run, State, UpdateRunRequest,
};
/// Response wrappers for the Run create handler.
#[path = "runs.crud.response.rs"]
mod response;
pub(crate) use response::CreatedRunResponse;
use crate::modules::api::service::runs_crud_service::{
    create_run as create_run_service, delete_run as delete_run_service, get_run as get_run_service,
    update_run as update_run_service,
};

/// Creates a Run for a persisted Flow.
#[utoipa::path(
    post,
    path = "/api/v1/runs",
    request_body = CreateRunRequest,
    responses((status = 200, description = "Created run", body = CreatedRunResponse))
)]
pub(crate) async fn create_run(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateRunRequest>,
) -> Result<Json<CreatedRunResponse>, ApiError> {
    let (run, origin) = create_run_service(&state, &headers, request).await?;
    Ok(Json(CreatedRunResponse { run, origin }))
}

/// Reads one non-deleted Run after authorization for its owning System.
#[utoipa::path(
    get,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses(
        (status = 200, description = "Run", body = Run),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn get_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(get_run_service(&state, &headers, &run_id).await?))
}

/// Updates the editable human-review fields of one non-deleted Run.
#[utoipa::path(
    put,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = UpdateRunRequest,
    responses(
        (status = 200, description = "Updated run", body = Run),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn update_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateRunRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        update_run_service(&state, &headers, &run_id, request).await?,
    ))
}

/// Soft-deletes one non-deleted Run and retains its execution record.
#[utoipa::path(
    delete,
    path = "/api/v1/runs/{run_id}",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses(
        (status = 200, description = "Soft-deleted run", body = Run),
        (status = 404, description = "Run not found")
    )
)]
pub(crate) async fn delete_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(delete_run_service(&state, &headers, &run_id).await?))
}
