use super::{ApiError, AppState, Arc, AxumPath, HeaderMap, Json, RunPlan, SetRunPlanRequest, State};
use crate::modules::api::service::runs_lifecycle_service::set_run_plan as set_run_plan_service;

/// Saves the plan of a Run: every changed area and the Flow that covers it.
///
/// Plan the artifacts before the test: each area takes `artifacts` `[{step_key, kind, title}]`
/// with kind `screenshot`, `video`, `build_log` or `test_summary`. For a UI flow plan a video of
/// the whole flow. A covered `look_ui` or `email` area needs a screenshot or a video. The test then
/// records each file, uploads it with `upload_run_artifact` (`name` = `title`) and cites the
/// returned url from step `step_key`.
#[utoipa::path(
    put,
    path = "/api/v1/runs/{run_id}/plan",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    request_body = SetRunPlanRequest,
    responses(
        (status = 200, description = "Saved plan", body = RunPlan),
        (status = 400, description = "Plan is empty, repeats a file, or names an unknown Flow"),
        (status = 409, description = "Run already has a result")
    )
)]
pub(crate) async fn set_run_plan(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<SetRunPlanRequest>,
) -> Result<Json<RunPlan>, ApiError> {
    Ok(Json(set_run_plan_service(&state, &headers, run_id, request).await?))
}
