#[test]
fn stored_run_projects_legacy_key_from_system_scoped_environment_reference() {
    let flow = super::Flow {
        id: "flow-1".to_string(),
        system_id: Some("00000000-0000-0000-0000-000000000001".to_string()),
        name: "Checkout".to_string(),
        skill: "Verify checkout".to_string(),
        created_at: "2026-08-18T00:00:00Z".to_string(),
    };
    let environment =
        super::EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference");

    let stored = super::stored_run(
        &flow,
        super::CreateRunOptions {
            trigger: super::RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment: Some(environment),
        },
    )
    .expect("stored run");

    assert_eq!(stored.run.environment_key.as_deref(), Some("staging"));
    assert_eq!(
        stored.run.environment.expect("environment").system_id(),
        "00000000-0000-0000-0000-000000000001"
    );
}
