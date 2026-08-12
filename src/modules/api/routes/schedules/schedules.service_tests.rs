use std::collections::BTreeMap;

use chrono::{TimeZone, Utc};

use super::{schedule_for_create_request, ApiError, CreateScheduleRequest, Flow, ScheduleCadence};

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
