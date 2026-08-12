use axum::http::HeaderMap;
use chrono::{DateTime, Utc};

use super::{
    delete_persisted_schedule, load_flow, load_schedule, load_schedules, next_weekday_run,
    normalized_system_id, now_iso, process_due_schedules, require_system_action,
    required_flow_system_id, save_schedule, ApiError, AppState, CreateScheduleRequest, Flow,
    PauseScheduleRequest, Schedule, ScheduleCadence, UpdateScheduleRequest, Uuid,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

#[cfg(test)]
#[path = "schedules.service_tests.rs"]
mod schedules_service_tests;

/// Processes due schedules and lists every persisted schedule.
pub(crate) async fn list_schedules(state: &AppState) -> Result<Vec<Schedule>, ApiError> {
    process_due_schedules(state).await?;
    let mut db = state.lock_db()?;
    load_schedules(&mut db)
}

/// Authorizes, processes, and lists schedules owned by one System.
pub(crate) async fn list_system_schedules(
    state: &AppState,
    headers: &HeaderMap,
    system_id: String,
) -> Result<Vec<Schedule>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    process_due_schedules(state).await?;
    let mut db = state.lock_db()?;
    Ok(load_schedules(&mut db)?
        .into_iter()
        .filter(|schedule| schedule.system_id == system_id)
        .collect())
}

/// Creates a schedule in the System that owns its target Flow.
pub(crate) async fn create_schedule(
    state: &AppState,
    request: CreateScheduleRequest,
) -> Result<Schedule, ApiError> {
    let flow = load_requested_flow(state, &request.flow_id)?;
    let system_id = required_flow_system_id(&flow)?.to_string();
    create_schedule_for_system(state, system_id, request, flow)
}

/// Authorizes and creates a schedule inside the selected System boundary.
pub(crate) async fn create_system_schedule(
    state: &AppState,
    headers: &HeaderMap,
    system_id: String,
    request: CreateScheduleRequest,
) -> Result<Schedule, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::TriggerRun).await?;
    let flow = load_requested_flow(state, &request.flow_id)?;
    let flow_system_id = required_flow_system_id(&flow)?;
    if flow_system_id != system_id {
        return Err(ApiError::BadRequest(
            "schedule flow must belong to the selected system".to_string(),
        ));
    }
    create_schedule_for_system(state, system_id, request, flow)
}

/// Loads one persisted schedule after authorizing its owning System.
pub(crate) async fn get_schedule(
    state: &AppState,
    headers: &HeaderMap,
    schedule_id: &str,
) -> Result<Schedule, ApiError> {
    let (schedule, _) =
        load_authorized_schedule(state, headers, schedule_id, SystemAction::ViewSystem).await?;
    Ok(schedule)
}

/// Replaces schedule configuration while preserving immutable occurrence history.
pub(crate) async fn update_schedule(
    state: &AppState,
    headers: &HeaderMap,
    schedule_id: &str,
    request: UpdateScheduleRequest,
) -> Result<Schedule, ApiError> {
    let (schedule, system_id) =
        load_authorized_schedule(state, headers, schedule_id, SystemAction::TriggerRun).await?;
    let flow = load_requested_flow(state, &request.flow_id)?;
    let flow_system_id = required_flow_system_id(&flow)?;
    if flow_system_id != system_id {
        return Err(ApiError::BadRequest(
            "schedule flow must belong to the selected system".to_string(),
        ));
    }
    let schedule = schedule_for_update_request(schedule, request, flow, Utc::now())?;
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)?;
    Ok(schedule)
}

/// Deletes one schedule after authorizing its owning System.
pub(crate) async fn delete_schedule(
    state: &AppState,
    headers: &HeaderMap,
    schedule_id: &str,
) -> Result<bool, ApiError> {
    let _ = load_authorized_schedule(state, headers, schedule_id, SystemAction::TriggerRun).await?;
    let mut db = state.lock_db()?;
    delete_persisted_schedule(&mut db, schedule_id)
}

/// Pauses a schedule without deleting it.
pub(crate) fn pause_schedule(
    state: &AppState,
    schedule_id: &str,
    request: PauseScheduleRequest,
) -> Result<Schedule, ApiError> {
    update_enabled(state, schedule_id, false, request.reason)
}

/// Resumes a paused schedule.
pub(crate) fn resume_schedule(state: &AppState, schedule_id: &str) -> Result<Schedule, ApiError> {
    update_enabled(state, schedule_id, true, None)
}

fn load_requested_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    let mut db = state.lock_db()?;
    load_flow(&mut db, flow_id)?.ok_or(ApiError::NotFound)
}

async fn load_authorized_schedule(
    state: &AppState,
    headers: &HeaderMap,
    schedule_id: &str,
    action: SystemAction,
) -> Result<(Schedule, String), ApiError> {
    let schedule = {
        let mut db = state.lock_db()?;
        load_schedule(&mut db, schedule_id)?.ok_or(ApiError::NotFound)?
    };
    let system_id = schedule_system_id(state, &schedule)?;
    require_system_action(state, headers, &system_id, action).await?;
    Ok((schedule, system_id))
}

fn schedule_system_id(state: &AppState, schedule: &Schedule) -> Result<String, ApiError> {
    if !schedule.system_id.trim().is_empty() {
        return normalized_system_id(&schedule.system_id);
    }
    let flow = load_requested_flow(state, &schedule.flow_id)?;
    normalized_system_id(required_flow_system_id(&flow)?)
}

/// Persists a weekday-daily schedule inside one System boundary.
fn create_schedule_for_system(
    state: &AppState,
    system_id: String,
    request: CreateScheduleRequest,
    flow: Flow,
) -> Result<Schedule, ApiError> {
    let now = now_iso();
    let schedule = schedule_for_create_request(
        system_id,
        request,
        flow,
        Uuid::new_v4().to_string(),
        now,
        Utc::now(),
    )?;
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)?;
    Ok(schedule)
}

/// Validates and constructs a schedule before it is persisted.
fn schedule_for_create_request(
    system_id: String,
    request: CreateScheduleRequest,
    flow: Flow,
    id: String,
    now: String,
    current_time: DateTime<Utc>,
) -> Result<Schedule, ApiError> {
    if request.environment_key.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment_key is required".to_string(),
        ));
    }
    let next_run_at = next_weekday_run(&request.local_time, &request.timezone, current_time)?;
    Ok(Schedule {
        id,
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
    })
}

fn schedule_for_update_request(
    mut schedule: Schedule,
    request: UpdateScheduleRequest,
    flow: Flow,
    current_time: DateTime<Utc>,
) -> Result<Schedule, ApiError> {
    let environment_key = request.environment_key.trim().to_string();
    if environment_key.is_empty() {
        return Err(ApiError::BadRequest(
            "environment_key is required".to_string(),
        ));
    }
    if schedule.last_scheduled_run_id.is_some() && schedule.flow_id != flow.id {
        return Err(ApiError::BadRequest(
            "schedule flow_id cannot change after scheduled runs exist".to_string(),
        ));
    }
    schedule.system_id = required_flow_system_id(&flow)?.to_string();
    schedule.flow_id = flow.id;
    schedule.flow_version = Some(flow.created_at);
    schedule.environment_key = environment_key;
    schedule.local_time = request.local_time;
    schedule.timezone = request.timezone;
    schedule.next_run_at =
        next_weekday_run(&schedule.local_time, &schedule.timezone, current_time)?;
    schedule.updated_at = now_iso();
    Ok(schedule)
}

/// Updates schedule enabled state for pause/resume routes.
fn update_enabled(
    state: &AppState,
    schedule_id: &str,
    enabled: bool,
    reason: Option<String>,
) -> Result<Schedule, ApiError> {
    let mut schedule = {
        let mut db = state.lock_db()?;
        load_schedule(&mut db, schedule_id)?.ok_or(ApiError::NotFound)?
    };
    schedule.enabled = enabled;
    schedule.paused_reason = if enabled { None } else { reason };
    schedule.updated_at = now_iso();
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)?;
    Ok(schedule)
}
