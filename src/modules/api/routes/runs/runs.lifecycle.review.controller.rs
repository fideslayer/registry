use super::{
    ApiError, AppState, Arc, AxumPath, HeaderMap, Json, ReviewRequest, Run, State,
};
use crate::modules::api::service::runs_lifecycle_service::review_run as review_run_service;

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
