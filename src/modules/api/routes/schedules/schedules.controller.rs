use axum::http::HeaderMap;
use chrono::Utc;

use super::{
    load_flow, load_schedule, load_schedules, next_weekday_run, normalized_system_id, now_iso,
    process_due_schedules, require_system_action, required_flow_system_id, save_schedule, ApiError,
    AppState, Arc, AxumPath, CreateScheduleRequest, Flow, Json, PauseScheduleRequest, Schedule,
    ScheduleCadence, State, Uuid,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// List schedules after processing any due occurrences.
pub(crate) async fn list_schedules(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    process_due_schedules(&state).await?;
    let mut db = state.lock_db()?;
    Ok(Json(load_schedules(&mut db)?))
}

/// List schedules scoped to one System page.
pub(crate) async fn list_system_schedules(
    State(state): State<Arc<AppState>>,
    AxumPath(system_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    process_due_schedules(&state).await?;
    let mut db = state.lock_db()?;
    Ok(Json(
        load_schedules(&mut db)?
            .into_iter()
            .filter(|schedule| schedule.system_id == system_id)
            .collect(),
    ))
}

/// Create or replace the one weekday-daily schedule for a flow/environment.
pub(crate) async fn create_schedule(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, &request.flow_id)?.ok_or(ApiError::NotFound)?
    };
    let system_id = required_flow_system_id(&flow)?.to_string();
    create_schedule_for_system(&state, system_id, request, flow)
}

/// Create a schedule from the owning System page.
pub(crate) async fn create_system_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(system_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::TriggerRun).await?;
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, &request.flow_id)?.ok_or(ApiError::NotFound)?
    };
    let flow_system_id = required_flow_system_id(&flow)?;
    if flow_system_id != system_id {
        return Err(ApiError::BadRequest(
            "schedule flow must belong to the selected system".to_string(),
        ));
    }
    create_schedule_for_system(&state, system_id, request, flow)
}

/// Persists a weekday-daily schedule inside one System boundary.
fn create_schedule_for_system(
    state: &AppState,
    system_id: String,
    request: CreateScheduleRequest,
    flow: Flow,
) -> Result<Json<Schedule>, ApiError> {
    if request.environment_key.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment_key is required".to_string(),
        ));
    }
    let now = now_iso();
    let next_run_at = next_weekday_run(&request.local_time, &request.timezone, Utc::now())?;
    let schedule = Schedule {
        id: Uuid::new_v4().to_string(),
        system_id,
        flow_id: flow.id,
        flow_version: Some(flow.created_at),
        environment_key: request.environment_key.trim().to_string(),
        enabled: true,
        cadence: ScheduleCadence::WeekdayDaily,
        local_time: request.local_time,
        timezone: request.timezone,
        next_run_at,
        last_scheduled_run_id: None,
        last_scheduled_run_status: None,
        paused_reason: None,
        last_occurrence: None,
        created_at: now.clone(),
        updated_at: now,
    };
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)?;
    Ok(Json(schedule))
}

/// Pause a schedule without deleting it.
pub(crate) async fn pause_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
    Json(request): Json<PauseScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    update_enabled(&state, &schedule_id, false, request.reason)
}

/// Resume a paused schedule.
pub(crate) async fn resume_schedule(
    State(state): State<Arc<AppState>>,
    AxumPath(schedule_id): AxumPath<String>,
) -> Result<Json<Schedule>, ApiError> {
    update_enabled(&state, &schedule_id, true, None)
}

/// Updates schedule enabled state for pause/resume routes.
fn update_enabled(
    state: &AppState,
    schedule_id: &str,
    enabled: bool,
    reason: Option<String>,
) -> Result<Json<Schedule>, ApiError> {
    let mut schedule = {
        let mut db = state.lock_db()?;
        load_schedule(&mut db, schedule_id)?.ok_or(ApiError::NotFound)?
    };
    schedule.enabled = enabled;
    schedule.paused_reason = if enabled { None } else { reason };
    schedule.updated_at = now_iso();
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)?;
    Ok(Json(schedule))
}
