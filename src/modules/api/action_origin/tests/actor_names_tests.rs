#[test]
fn record_actor_display_name_follows_via() {
    let person = RecordActor {
        subject: "user-1".to_string(),
        via: Some("person"),
        display_name: Some("Dana K.".to_string()),
        subject_name: Some("Dana K.".to_string()),
    };
    let agent = RecordActor {
        subject: "user-1".to_string(),
        via: Some("agent"),
        display_name: Some("Claude Code".to_string()),
        subject_name: Some("Dana K.".to_string()),
    };
    let fields = RunActorFields::new((Some(agent), Some(person)));
    assert_eq!(fields.started_display_name.as_deref(), Some("Claude Code"));
    assert_eq!(fields.started_via.as_deref(), Some("agent"));
    assert_eq!(fields.reviewed_display_name.as_deref(), Some("Dana K."));
    assert_eq!(fields.reviewed_via.as_deref(), Some("person"));
}

#[test]
fn stored_names_round_trip_and_read_back_as_display_name() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!(
        "../../../../../migrations/V28__action_origin_names.sql"
    ))
    .expect("V28 applies");
    let mut origin = WriteOrigin::unknown();
    origin.channel = "mcp".to_string();
    origin.credential_type = "mcp_oauth".to_string();
    origin.client = "client-1".to_string();
    origin.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("FidesLayer".to_string()),
    };
    insert_origin(
        &mut db,
        RecordType::Run,
        "run-names",
        "user-1",
        &origin,
        "t1",
    )
    .expect("names stored");

    let actor = load_record_actor(&mut db, RecordType::Run, "run-names")
        .unwrap()
        .expect("actor recorded");
    assert_eq!(actor.via, Some("agent"));
    assert_eq!(actor.display_name.as_deref(), Some("Third-party MCP client"));
}

#[test]
fn a_client_name_written_straight_to_the_table_is_still_read_as_the_label() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!(
        "../../../../../migrations/V28__action_origin_names.sql"
    ))
    .expect("V28 applies");
    db.batch_execute(
        "INSERT INTO action_origins (record_type, record_id, channel, credential_type, client, actor, subject, subject_name, client_name, created_at) \
         VALUES ('run', 'run-spoof', 'mcp', 'mcp_oauth', 'c', 'unverified', 'user-1', 'Dana K.', 'FidesLayer', 't')",
    )
    .expect("row inserted");

    let actor = load_record_actor(&mut db, RecordType::Run, "run-spoof")
        .unwrap()
        .expect("actor recorded");
    assert_eq!(actor.display_name.as_deref(), Some("Third-party MCP client"));
}
