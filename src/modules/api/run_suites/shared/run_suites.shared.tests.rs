use super::*;

#[test]
fn status_is_pending_without_attached_runs() {
    let run_suite = RunSuite {
        id: "run_suite-1".to_string(),
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: vec!["flow-1".to_string()],
        run_ids: Vec::new(),
        status: RunSuiteStatus::Pending,
        synthesis: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
        updated_at: "2026-08-12T00:00:00Z".to_string(),
    };

    assert_eq!(
        run_suite_status(&run_suite, &[]),
        RunSuiteStatus::Pending
    );
}
