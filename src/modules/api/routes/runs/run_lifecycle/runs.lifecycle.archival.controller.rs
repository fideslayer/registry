use super::{ApiError, AppState, Arc, AxumPath, HeaderMap, Json, Run, State};
use crate::modules::api::service::runs_lifecycle_service::{
    archive_run as archive_run_service, unarchive_run as unarchive_run_service,
};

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
