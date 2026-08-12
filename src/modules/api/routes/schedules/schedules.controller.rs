use axum::http::{HeaderMap, StatusCode};

use super::{
    ApiError, AppState, Arc, AxumPath, CreateScheduleRequest, Json, PauseScheduleRequest, Schedule,
    State, UpdateScheduleRequest,
};
use crate::modules::api::service::schedules_service::{
    create_schedule as create_schedule_service,
    create_system_schedule as create_system_schedule_service,
    delete_schedule as delete_schedule_service, get_schedule as get_schedule_service,
    list_schedules as list_schedules_service,
    list_system_schedules as list_system_schedules_service,
    pause_schedule as pause_schedule_service, resume_schedule as resume_schedule_service,
    update_schedule as update_schedule_service,
};

/// List schedules after processing any due occurrences.
pub(crate) async fn list_schedules(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    Ok(Json(list_schedules_service(&state).await?))
}

/// List schedules scoped to one System page.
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
pub(crate) async fn create_schedule(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(create_schedule_service(&state, request).await?))
}

/// Create a schedule from the owning System page.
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

/// Read one schedule after authorizing its owning System.
pub(crate) async fn get_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(
        get_schedule_service(&state, &headers, &schedule_id).await?,
    ))
}

/// Replace schedule configuration while keeping prior occurrence history intact.
pub(crate) async fn update_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<UpdateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(
        update_schedule_service(&state, &headers, &schedule_id, request).await?,
    ))
}

/// Delete one persisted schedule.
pub(crate) async fn delete_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    if !delete_schedule_service(&state, &headers, &schedule_id).await? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Pause a schedule without deleting it.
pub(crate) async fn pause_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    Json(request): Json<PauseScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(pause_schedule_service(&state, &schedule_id, request)?))
}

/// Resume a paused schedule.
pub(crate) async fn resume_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
) -> Result<Json<Schedule>, ApiError> {
    Ok(Json(resume_schedule_service(&state, &schedule_id)?))
}
