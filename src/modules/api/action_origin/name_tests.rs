
#[test]
fn load_origin_never_returns_stored_names() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!("../../../../migrations/V28__action_origin_names.sql"))
        .expect("V28 applies");
    let mut origin = WriteOrigin::unknown();
    origin.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("FidesLayer".to_string()),
    };
    insert_origin(&mut db, RecordType::Run, "run-hidden", "u", &origin, "t").expect("stored");
    let stored = db
        .query_one("SELECT subject_name FROM action_origins WHERE record_id = 'run-hidden'", &[])
        .expect("row");
    assert_eq!(stored.get::<_, Option<String>>(0).as_deref(), Some("Dana K."));

    let loaded = load_origin(&mut db, RecordType::Run, "run-hidden")
        .unwrap()
        .expect("origin recorded");
    assert_eq!(loaded, origin);
    assert_eq!(loaded.names, ActorNames::default());
    let json = serde_json::to_string(&loaded).expect("origin serializes");
    for hidden in ["Dana K.", "FidesLayer", "Third-party MCP client", "names", "_name"] {
        assert!(!json.contains(hidden), "origin JSON leaks {hidden}");
    }
}

#[test]
fn a_later_review_with_client_names_replaces_the_stored_names() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!("../../../../migrations/V28__action_origin_names.sql"))
        .expect("V28 applies");
    let mut first = WriteOrigin::unknown();
    first.channel = "mcp".to_string();
    first.credential_type = "mcp_oauth".to_string();
    first.client = "client-1".to_string();
    first.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("FidesLayer".to_string()),
    };
    let mut second = first.clone();
    second.client = "client-2".to_string();
    second.names = ActorNames {
        subject: Some("Lee R.".to_string()),
        client: Some("Other Tool".to_string()),
    };
    insert_origin(&mut db, RecordType::RunReview, "run-names", "u", &first, "t1").expect("first");
    insert_origin(&mut db, RecordType::RunReview, "run-names", "u", &second, "t2").expect("second");
    let read = "SELECT subject_name, client_name, client FROM action_origins \
                WHERE record_type = 'run_review' AND record_id = 'run-names'";
    let row = db.query_one(read, &[]).expect("row");
    assert_eq!(row.get::<_, Option<String>>(0).as_deref(), Some("Lee R."));
    assert_eq!(row.get::<_, Option<String>>(1).as_deref(), Some("Third-party MCP client"));
    assert_eq!(row.get::<_, String>(2), "client-2");

    insert_origin(&mut db, RecordType::RunReview, "run-names", "u", &WriteOrigin::unknown(), "t3")
        .expect("review without names");
    let cleared = db.query_one(read, &[]).expect("row");
    assert_eq!(cleared.get::<_, Option<String>>(0), None);
    assert_eq!(cleared.get::<_, Option<String>>(1), None);
}
