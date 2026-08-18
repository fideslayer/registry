use crate::modules::api::service::EnvironmentRef;
use chrono::{TimeZone, Utc};

use super::{schedule_for_create_request, ApiError, CreateScheduleRequest, Flow, ScheduleCadence};

fn flow() -> Flow {
    Flow {
        id: "flow-1".to_string(),
        system_id: Some("00000000-0000-0000-0000-000000000001".to_string()),
        name: "Checkout verification".to_string(),
        skill: "Verify checkout".to_string(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

#[test]
fn schedule_for_create_request_preserves_environment_and_schedule_fields() {
    let request = CreateScheduleRequest {
        flow_id: "flow-1".to_string(),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        local_time: "09:30".to_string(),
        timezone: "America/New_York".to_string(),
    };

    let schedule = schedule_for_create_request(
        "00000000-0000-0000-0000-000000000001".to_string(),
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
    assert_eq!(schedule.system_id, "00000000-0000-0000-0000-000000000001");
    assert_eq!(schedule.flow_id, "flow-1");
    assert_eq!(
        schedule.flow_version.as_deref(),
        Some("2026-08-12T00:00:00Z")
    );
    assert_eq!(schedule.environment.key().as_str(), "staging");
    assert!(schedule.enabled);
    assert_eq!(schedule.cadence, ScheduleCadence::WeekdayDaily);
    assert_eq!(schedule.local_time, "09:30");
    assert_eq!(schedule.timezone, "America/New_York");
}

#[test]
fn schedule_for_create_request_rejects_cross_system_environment() {
    let request = CreateScheduleRequest {
        flow_id: "flow-1".to_string(),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000002", "staging")
            .expect("environment reference"),
        local_time: "09:30".to_string(),
        timezone: "America/New_York".to_string(),
    };

    let error = schedule_for_create_request(
        "00000000-0000-0000-0000-000000000001".to_string(),
        request,
        flow(),
        "schedule-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
        Utc.with_ymd_and_hms(2026, 8, 12, 13, 30, 0)
            .single()
            .expect("valid timestamp"),
    )
    .expect_err("cross-system environment is invalid");

    assert!(matches!(
        error,
        ApiError::BadRequest(message)
            if message == "schedule environment must belong to the selected flow system"
    ));
}
