/// A database with the action-origin tables and display-name columns the loader reads.
fn loader_database() -> postgres::Client {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!(
        "../../../../../migrations/V28__action_origin_names.sql"
    ))
    .expect("V28 applies");
    db
}

#[test]
fn loaded_person_shows_their_own_name() {
    let mut db = loader_database();
    let mut origin = WriteOrigin::unknown();
    origin.channel = "ui".to_string();
    origin.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: None,
    };
    insert_origin(&mut db, RecordType::Run, "run-person", "user-1", &origin, "t1")
        .expect("stored");

    let actor = load_record_actor(&mut db, RecordType::Run, "run-person")
        .unwrap()
        .expect("actor recorded");
    assert_eq!(actor.via, Some("person"));
    assert_eq!(actor.display_name.as_deref(), Some("Dana K."));
}

#[test]
fn agent_row_without_a_client_name_still_reads_as_the_label() {
    let mut db = loader_database();
    db.batch_execute(
        "INSERT INTO action_origins (record_type, record_id, channel, credential_type, client, actor, subject, subject_name, client_name, created_at) \
         VALUES ('run', 'run-bare', 'mcp', 'mcp_oauth', 'c', 'unverified', 'user-1', 'Dana K.', NULL, 't')",
    )
    .expect("row inserted");

    let actor = load_record_actor(&mut db, RecordType::Run, "run-bare")
        .unwrap()
        .expect("actor recorded");
    assert_eq!(actor.via, Some("agent"));
    assert_eq!(actor.display_name.as_deref(), Some("Third-party MCP client"));
}
