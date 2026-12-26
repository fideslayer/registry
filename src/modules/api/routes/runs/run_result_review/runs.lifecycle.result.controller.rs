use super::{
    ApiError, AppState, Arc, AxumPath, HeaderMap, Json, Run, State, SubmitRunResultRequest,
};
use crate::modules::api::service::runs_lifecycle_service::submit_run_result as submit_run_result_service;

/// Records the one-time local-agent result for a Run.
///
/// For each artifact the plan asks of this Flow, the passed step `step_key` must cite the url of an
/// uploaded file of this Run with that kind and `name` = `title`, else the result is refused.
/// Upload first with `upload_run_artifact`.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/result",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = SubmitRunResultRequest,
    responses(
        (status = 200, description = "Recorded local-agent result", body = Run),
        (status = 400, description = "Run is not a ready local_agent Run"),
        (status = 409, description = "Run already has a result")
    )
)]
pub(crate) async fn submit_run_result(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<SubmitRunResultRequest>,
) -> Result<Json<Run>, ApiError> {
    Ok(Json(
        submit_run_result_service(&state, &headers, run_id, request).await?,
    ))
}
