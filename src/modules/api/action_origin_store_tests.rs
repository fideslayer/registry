use super::action_origin::RecordType;
use super::action_origin_read::load_origin;
use super::action_origin_store::insert_origin;

#[test]
fn stored_origin_round_trips_per_record_type() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V22 applies");
    db.batch_execute(include_str!("../../../migrations/V28__action_origin_names.sql"))
        .expect("V28 applies");
    let origin = super::action_origin::WriteOrigin {
        channel: "mcp".to_string(),
        credential_type: "mcp_oauth".to_string(),
        client: "client-1".to_string(),
        actor: "unverified".to_string(),
        names: super::action_origin::ActorNames::default(),
    };
    insert_origin(
        &mut db,
        RecordType::Run,
        "run-1",
        "user-1",
        &origin,
        "2026-12-05T00:00:00Z",
    )
    .expect("run origin stored");
    insert_origin(
        &mut db,
        RecordType::Report,
        "run-1",
        "user-1",
        &super::action_origin::WriteOrigin::unknown(),
        "2026-12-05T00:00:01Z",
    )
    .expect("report origin stored under its own type");

    assert_eq!(
        load_origin(&mut db, RecordType::Run, "run-1").unwrap(),
        Some(origin)
    );
    assert_eq!(
        load_origin(&mut db, RecordType::Report, "run-1").unwrap(),
        Some(super::action_origin::WriteOrigin::unknown())
    );
    assert_eq!(
        load_origin(&mut db, RecordType::Run, "missing").unwrap(),
        None
    );
}

#[test]
fn table_rejects_values_outside_the_contract() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V22 applies");
    db.batch_execute(include_str!("../../../migrations/V28__action_origin_names.sql"))
        .expect("V28 applies");
    let mut bad = super::action_origin::WriteOrigin::unknown();
    bad.channel = "sms".to_string();
    assert!(insert_origin(&mut db, RecordType::Report, "r-1", "u", &bad, "t").is_err());
}

#[test]
fn a_client_chosen_name_is_stored_as_the_fixed_label() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!(
        "../../../migrations/V28__action_origin_names.sql"
    ))
    .expect("V28 applies");
    let mut origin = super::action_origin::WriteOrigin::unknown();
    origin.names = super::action_origin::ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("FidesLayer".to_string()),
    };
    insert_origin(&mut db, RecordType::Run, "run-7", "u", &origin, "t").expect("stored");

    let row = db
        .query_one(
            "SELECT subject_name, client_name FROM action_origins WHERE record_id = 'run-7'",
            &[],
        )
        .expect("row");
    assert_eq!(row.get::<_, Option<String>>(0).as_deref(), Some("Dana K."));
    assert_eq!(
        row.get::<_, Option<String>>(1).as_deref(),
        Some("Third-party MCP client")
    );
}
