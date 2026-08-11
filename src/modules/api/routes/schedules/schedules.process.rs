use chrono::Utc;

use super::{
    create_run_for_flow, following_weekday_run, is_due, load_flow, load_runs, load_schedules,
    now_iso, save_schedule, ApiError, AppState, CreateRunOptions, RunStatus, RunTrigger, Schedule,
    ScheduleRunStatus, ScheduledOccurrence,
};

/// Process due schedules using the existing flow run path.
pub(crate) async fn process_due_schedules(state: &AppState) -> Result<(), ApiError> {
    let schedules = {
        let mut db = state.lock_db()?;
        load_schedules(&mut db)?
    };
    for schedule in schedules {
        if schedule.enabled && is_due(&schedule.next_run_at, Utc::now())? {
            process_due_schedule(state, schedule).await?;
        }
    }
    Ok(())
}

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
    let mut db = state.lock_db()?;
    save_schedule(&mut db, &schedule)
}

async fn enqueue_scheduled_run(
    state: &AppState,
    schedule: &mut Schedule,
    scheduled_for: String,
) -> Result<(), ApiError> {
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, &schedule.flow_id)?.ok_or(ApiError::NotFound)?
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

fn active_scheduled_run(state: &AppState, schedule: &Schedule) -> Result<Option<String>, ApiError> {
    let mut db = state.lock_db()?;
    Ok(load_runs(&mut db)?.into_iter().find_map(|stored| {
        let active = matches!(
            stored.run.status,
            RunStatus::Initializing | RunStatus::Running
        );
        let same_scope = stored.run.flow_id == schedule.flow_id
            && stored.run.schedule_id.as_deref() == Some(schedule.id.as_str());
        active.then_some(stored.run.id).filter(|_| same_scope)
    }))
}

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
