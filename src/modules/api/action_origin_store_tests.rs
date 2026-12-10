use super::action_origin::RecordType;
use super::action_origin_read::load_origin;
use super::action_origin_store::insert_origin;

#[test]
fn stored_origin_round_trips_per_record_type() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V22 applies");
    db.batch_execute(include_str!("../../../migrations/V27__action_origin_names.sql"))
        .expect("V27 applies");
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
    db.batch_execute(include_str!("../../../migrations/V27__action_origin_names.sql"))
        .expect("V27 applies");
    let mut bad = super::action_origin::WriteOrigin::unknown();
    bad.channel = "sms".to_string();
    assert!(insert_origin(&mut db, RecordType::Report, "r-1", "u", &bad, "t").is_err());
}
