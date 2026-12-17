use super::{
    ApiError, AppState, Arc, AxumPath, DraftAreaFlowRequest, HeaderMap, Json, PlanArea,
    PlanAreaNotApplicableRequest, State,
};
use crate::modules::api::service::runs_lifecycle_service::runs_plan_area_service::{
    change_area, AreaChange,
};

/// The agent drafts a Flow for an uncovered area.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/plan/areas/{area_id}/flow-draft",
    params(
        ("run_id" = String, Path, description = "Persisted Run identifier"),
        ("area_id" = String, Path, description = "Area id inside the plan")
    ),
    request_body = DraftAreaFlowRequest,
    responses(
        (status = 200, description = "The area with its draft Flow", body = PlanArea),
        (status = 409, description = "The area is not uncovered, or the Run has no plan")
    )
)]
pub(crate) async fn draft_plan_area_flow(
    State(state): State<Arc<AppState>>,
    AxumPath((run_id, area_id)): AxumPath<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<DraftAreaFlowRequest>,
) -> Result<Json<PlanArea>, ApiError> {
    let change = AreaChange::Draft(request);
    Ok(Json(change_area(&state, &headers, &run_id, &area_id, change).await?))
}

/// Accepts the drafted Flow: the area becomes covered by it.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/plan/areas/{area_id}/accept-flow",
    params(
        ("run_id" = String, Path, description = "Persisted Run identifier"),
        ("area_id" = String, Path, description = "Area id inside the plan")
    ),
    responses(
        (status = 200, description = "The covered area", body = PlanArea),
        (status = 409, description = "The area has no draft Flow")
    )
)]
pub(crate) async fn accept_plan_area_flow(
    State(state): State<Arc<AppState>>,
    AxumPath((run_id, area_id)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<PlanArea>, ApiError> {
    Ok(Json(change_area(&state, &headers, &run_id, &area_id, AreaChange::Accept).await?))
}

/// Records that no check applies to an uncovered area.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/plan/areas/{area_id}/not-applicable",
    params(
        ("run_id" = String, Path, description = "Persisted Run identifier"),
        ("area_id" = String, Path, description = "Area id inside the plan")
    ),
    request_body = PlanAreaNotApplicableRequest,
    responses(
        (status = 200, description = "The not-applicable area", body = PlanArea),
        (status = 400, description = "The area is not uncovered or the reason is blank")
    )
)]
pub(crate) async fn record_plan_area_not_applicable(
    State(state): State<Arc<AppState>>,
    AxumPath((run_id, area_id)): AxumPath<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<PlanAreaNotApplicableRequest>,
) -> Result<Json<PlanArea>, ApiError> {
    let change = AreaChange::NotApplicable(request);
    Ok(Json(change_area(&state, &headers, &run_id, &area_id, change).await?))
}
