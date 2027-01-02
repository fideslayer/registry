#[test]
fn run_actor_fields_carry_via_and_the_agent_label() {
    let fields = RunActorFields::new((
        Some(RecordActor {
            subject: "user-1".to_string(),
            via: Some("agent"),
            display_name: Some("Third-party MCP client".to_string()),
            subject_name: Some("Dana K.".to_string()),
        }),
        None,
    ));
    assert_eq!(fields.started_by.as_deref(), Some("user-1"));
    assert_eq!(fields.started_via.as_deref(), Some("agent"));
    assert_eq!(
        fields.started_display_name.as_deref(),
        Some("Third-party MCP client")
    );
    assert_eq!(fields.reviewed_by, None);
}
