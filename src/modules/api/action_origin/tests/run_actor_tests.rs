#[test]
fn run_actor_fields_carry_via_and_leave_display_name_null() {
    let fields = crate::modules::api::run_response::RunActorFields::new((
        Some(crate::modules::api::action_origin_actor_read::RecordActor {
            subject: "user-1".to_string(),
            via: Some("agent"),
            display_name: None,
            subject_name: None,
        }),
        None,
    ));
    assert_eq!(fields.started_by.as_deref(), Some("user-1"));
    assert_eq!(fields.started_via.as_deref(), Some("agent"));
    assert_eq!(fields.started_display_name, None);
    assert_eq!(fields.reviewed_by, None);
}
