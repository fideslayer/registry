use super::{ApiError, AppState, Arc, AxumPath, HeaderMap, Json, RunPlan, SetRunPlanRequest, State};
use crate::modules::api::service::runs_lifecycle_service::set_run_plan as set_run_plan_service;

/// Saves the plan of a Run: every changed area and the Flow that covers it.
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
