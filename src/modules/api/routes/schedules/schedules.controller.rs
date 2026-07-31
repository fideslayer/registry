use chrono::Utc;

use super::{
    create_run_for_flow, following_weekday_run, is_due, load_flow, load_runs, load_schedule,
    load_schedules, next_weekday_run, now_iso, save_schedule, ApiError, AppState, Arc, AxumPath,
    CreateRunOptions, CreateScheduleRequest, Json, PauseScheduleRequest, RunStatus, RunTrigger,
    Schedule, ScheduleCadence, ScheduleRunStatus, ScheduledOccurrence, State, Uuid,
};

/// List schedules after processing any due occurrences.
pub(crate) async fn list_schedules(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Schedule>>, ApiError> {
    process_due_schedules(&state).await?;
    let db = state.lock_db()?;
    Ok(Json(load_schedules(&db)?))
}

/// Create or replace the one weekday-daily schedule for a flow/environment.
pub(crate) async fn create_schedule(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateScheduleRequest>,
) -> Result<Json<Schedule>, ApiError> {
    if request.environment_key.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment_key is required".to_string(),
        ));
    }
    let now = now_iso();
    let next_run_at = next_weekday_run(&request.local_time, &request.timezone, Utc::now())?;
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &request.flow_id)?.ok_or(ApiError::NotFound)?
    };
    let schedule = Schedule {
        id: Uuid::new_v4().to_string(),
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
    let db = state.lock_db()?;
    save_schedule(&db, &schedule)?;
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
        let db = state.lock_db()?;
        load_schedule(&db, schedule_id)?.ok_or(ApiError::NotFound)?
    };
    schedule.enabled = enabled;
    schedule.paused_reason = if enabled { None } else { reason };
    schedule.updated_at = now_iso();
    let db = state.lock_db()?;
    save_schedule(&db, &schedule)?;
    Ok(Json(schedule))
}

/// Process due schedules using the existing flow run path.
pub(crate) async fn process_due_schedules(state: &AppState) -> Result<(), ApiError> {
    let schedules = {
        let db = state.lock_db()?;
        load_schedules(&db)?
    };
    for schedule in schedules {
        if schedule.enabled && is_due(&schedule.next_run_at, Utc::now())? {
            process_due_schedule(state, schedule).await?;
        }
    }
    Ok(())
}

/// Processes one due schedule occurrence and stores the outcome.
async fn process_due_schedule(state: &AppState, mut schedule: Schedule) -> Result<(), ApiError> {
    let scheduled_for = schedule.next_run_at.clone();
    schedule.next_run_at =
        following_weekday_run(&schedule.local_time, &schedule.timezone, &scheduled_for)?;
    if let Some(active_run_id) = active_scheduled_run(state, &schedule)? {
        mark_occurrence(
            &mut schedule,
            scheduled_for,
            ScheduleRunStatus::SkippedOverlap,
            Some(active_run_id),
            0,
        );
    } else {
        enqueue_scheduled_run(state, &mut schedule, scheduled_for).await?;
    }
    schedule.updated_at = now_iso();
    let db = state.lock_db()?;
    save_schedule(&db, &schedule)
}

/// Enqueues one scheduled run through the shared flow run path.
async fn enqueue_scheduled_run(
    state: &AppState,
    schedule: &mut Schedule,
    scheduled_for: String,
) -> Result<(), ApiError> {
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &schedule.flow_id)?.ok_or(ApiError::NotFound)?
    };
    let stored = create_run_for_flow(
        state,
        &flow,
        CreateRunOptions {
            trigger: RunTrigger::Scheduled,
            schedule_id: Some(schedule.id.clone()),
            scheduled_for: Some(scheduled_for.clone()),
            environment_key: Some(schedule.environment_key.clone()),
        },
    )
    .await?;
    schedule.last_scheduled_run_id = Some(stored.run.id);
    schedule.last_scheduled_run_status = Some(ScheduleRunStatus::Run(stored.run.status));
    mark_occurrence(
        schedule,
        scheduled_for,
        ScheduleRunStatus::Enqueued,
        None,
        1,
    );
    Ok(())
}

/// Finds an active scheduled run that would overlap this schedule.
fn active_scheduled_run(state: &AppState, schedule: &Schedule) -> Result<Option<String>, ApiError> {
    let db = state.lock_db()?;
    Ok(load_runs(&db)?.into_iter().find_map(|stored| {
        let active = matches!(
            stored.run.status,
            RunStatus::Initializing | RunStatus::Running
        );
        let same_scope = stored.run.flow_id == schedule.flow_id
            && stored.run.schedule_id.as_deref() == Some(schedule.id.as_str());
        active.then_some(stored.run.id).filter(|_| same_scope)
    }))
}

/// Records a processed schedule occurrence on the schedule.
fn mark_occurrence(
    schedule: &mut Schedule,
    scheduled_for: String,
    status: ScheduleRunStatus,
    active_run_id: Option<String>,
    attempt_count: u8,
) {
    schedule.last_scheduled_run_status = Some(status.clone());
    schedule.last_occurrence = Some(ScheduledOccurrence {
        schedule_id: schedule.id.clone(),
        scheduled_for,
        status,
        active_run_id,
        attempt_count,
        next_run_at: schedule.next_run_at.clone(),
        processed_at: now_iso(),
    });
}
