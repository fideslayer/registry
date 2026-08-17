use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateScheduleRequest, Json, PauseScheduleRequest, Schedule,
    State,
};
use crate::modules::api::service::schedules_service::{
    create_schedule as create_schedule_service,
    create_system_schedule as create_system_schedule_service,
    list_schedules as list_schedules_service,
    list_system_schedules as list_system_schedules_service,
    pause_schedule as pause_schedule_service, resume_schedule as resume_schedule_service,
};

/// List schedules after processing any due occurrences.
#[utoipa::path(
    get,
    path = "/api/v1/schedules",
    responses((status = 200, description = "Schedules", body = [Schedule]))
)]
pub(crate) async fn list_schedules(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    Ok(Json(list_schedules_service(&state).await?))
}

/// List schedules scoped to one System page.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/schedules",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses((status = 200, description = "System schedules", body = [Schedule]))
)]
pub(crate) async fn list_system_schedules(
    State(state): State<Arc<AppState>>,
    AxumPath(system_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    Ok(Json(
        list_system_schedules_service(&state, &headers, system_id).await?,
    ))
}

/// Create or replace the one weekday-daily schedule for a flow/environment.
#[utoipa::path(
    post,
    path = "/api/v1/schedules",
    request_body = CreateScheduleRequest,
    responses((status = 200, description = "Created schedule", body = Schedule))
)]
pub(crate) async fn create_schedule(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(create_schedule_service(&state, request).await?))
}

/// Create a schedule from the owning System page.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/schedules",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = CreateScheduleRequest,
    responses((status = 200, description = "Created system schedule", body = Schedule))
)]
pub(crate) async fn create_system_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(system_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(
        create_system_schedule_service(&state, &headers, system_id, request).await?,
    ))
}

/// Pause a schedule without deleting it.
#[utoipa::path(
    post,
    path = "/api/v1/schedules/{schedule_id}/pause",
    params(("schedule_id" = String, Path, description = "Persisted Schedule identifier")),
    request_body = PauseScheduleRequest,
    responses((status = 200, description = "Paused schedule", body = Schedule))
)]
pub(crate) async fn pause_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    Json(request): Json<PauseScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(pause_schedule_service(&state, &schedule_id, request)?))
}

/// Resume a paused schedule.
#[utoipa::path(
    post,
    path = "/api/v1/schedules/{schedule_id}/resume",
    params(("schedule_id" = String, Path, description = "Persisted Schedule identifier")),
    responses((status = 200, description = "Resumed schedule", body = Schedule))
)]
pub(crate) async fn resume_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(resume_schedule_service(&state, &schedule_id)?))
}
