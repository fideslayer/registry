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
    let stored: Option<String> = db
        .query_one(
            "SELECT client_name FROM action_origins WHERE record_id = 'run-names'",
            &[],
        )
        .expect("row")
        .get(0);
    assert_eq!(stored.as_deref(), Some("Third-party MCP client"));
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
