use std::collections::BTreeMap;

use chrono::{TimeZone, Utc};

use super::{
    schedule_for_create_request, schedule_for_update_request, ApiError, CreateScheduleRequest,
    Flow, Schedule, ScheduleCadence, UpdateScheduleRequest,
};

fn flow() -> Flow {
    Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout verification".to_string(),
        site_url: "https://example.test".to_string(),
        environments: BTreeMap::default(),
        goal: "Verify checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: None,
        agent_count: None,
        agent_roles: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

fn schedule() -> Schedule {
    Schedule {
        id: "schedule-1".to_string(),
        system_id: "system-1".to_string(),
        flow_id: "flow-1".to_string(),
        flow_version: Some("2026-08-12T00:00:00Z".to_string()),
        environment_key: "staging".to_string(),
        enabled: true,
        cadence: ScheduleCadence::WeekdayDaily,
        local_time: "09:30".to_string(),
        timezone: "America/New_York".to_string(),
        next_run_at: "2026-08-12T13:30:00Z".to_string(),
        last_scheduled_run_id: None,
        last_scheduled_run_status: None,
        paused_reason: None,
        last_occurrence: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
        updated_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

#[test]
fn schedule_for_create_request_trims_environment_key_and_preserves_schedule_fields() {
    let request = CreateScheduleRequest {
        flow_id: "flow-1".to_string(),
        environment_key: "  staging  ".to_string(),
        local_time: "09:30".to_string(),
        timezone: "America/New_York".to_string(),
    };

    let schedule = schedule_for_create_request(
        "system-1".to_string(),
        request,
        flow(),
        "schedule-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
        Utc.with_ymd_and_hms(2026, 8, 12, 13, 30, 0)
            .single()
            .expect("valid timestamp"),
    )
    .expect("valid schedule request");

    assert_eq!(schedule.id, "schedule-1");
    assert_eq!(schedule.system_id, "system-1");
    assert_eq!(schedule.flow_id, "flow-1");
    assert_eq!(
        schedule.flow_version.as_deref(),
        Some("2026-08-12T00:00:00Z")
    );
    assert_eq!(schedule.environment_key, "staging");
    assert!(schedule.enabled);
    assert_eq!(schedule.cadence, ScheduleCadence::WeekdayDaily);
    assert_eq!(schedule.local_time, "09:30");
    assert_eq!(schedule.timezone, "America/New_York");
}

#[test]
fn schedule_for_create_request_rejects_blank_environment_key() {
    let request = CreateScheduleRequest {
        flow_id: "flow-1".to_string(),
        environment_key: "  ".to_string(),
        local_time: "09:30".to_string(),
        timezone: "America/New_York".to_string(),
    };

    let error = schedule_for_create_request(
        "system-1".to_string(),
        request,
        flow(),
        "schedule-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
        Utc.with_ymd_and_hms(2026, 8, 12, 13, 30, 0)
            .single()
            .expect("valid timestamp"),
    )
    .expect_err("blank environment key is invalid");

    assert!(matches!(
        error,
        ApiError::BadRequest(message) if message == "environment_key is required"
    ));
}

#[test]
fn schedule_update_keeps_history_safe_when_runs_exist() {
    let mut persisted = schedule();
    persisted.last_scheduled_run_id = Some("run-1".to_string());

    let error = schedule_for_update_request(
        persisted,
        UpdateScheduleRequest {
            flow_id: "flow-2".to_string(),
            environment_key: "staging".to_string(),
            local_time: "11:00".to_string(),
            timezone: "America/New_York".to_string(),
        },
        Flow {
            id: "flow-2".to_string(),
            ..flow()
        },
        Utc.with_ymd_and_hms(2026, 8, 12, 13, 30, 0)
            .single()
            .expect("valid timestamp"),
    )
    .expect_err("changing flow after scheduled runs exist is unsafe");

    assert!(matches!(
        error,
        ApiError::BadRequest(message)
            if message == "schedule flow_id cannot change after scheduled runs exist"
    ));
}
