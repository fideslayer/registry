use super::action_origin::{ActorNames, RecordType, WriteOrigin, safe_client};
use super::action_origin_read::{RecordActor, load_origin, load_record_actor};
use super::action_origin_store::insert_origin;
use super::run_response::RunActorFields;

#[test]
fn session_bearer_maps_to_ui_with_its_client() {
    let origin = WriteOrigin::from_bearer(Some("session"), Some("web-app"));
    assert_eq!(origin.channel, "ui");
    assert_eq!(origin.credential_type, "session");
    assert_eq!(origin.client, "web-app");
    assert_eq!(origin.actor, "unverified");
}

#[test]
fn api_token_bearer_maps_to_api() {
    let origin = WriteOrigin::from_bearer(Some("api_token"), Some("tok.1"));
    assert_eq!(origin.channel, "api");
    assert_eq!(origin.credential_type, "api_token");
    assert_eq!(origin.client, "tok.1");
}

#[test]
fn absent_credential_type_maps_to_unknown_facts() {
    let origin = WriteOrigin::from_bearer(None, Some("azp-1"));
    assert_eq!(origin, WriteOrigin::unknown());
}

#[test]
fn unsafe_client_id_becomes_dash() {
    let origin = WriteOrigin::from_bearer(Some("session"), Some("bad client!"));
    assert_eq!(origin.client, "-");
    assert_eq!(origin.channel, "ui");
}

#[test]
fn safe_client_accepts_the_contract_set_only() {
    assert_eq!(safe_client(Some("A-z_0.9:@|")), "A-z_0.9:@|");
    assert_eq!(safe_client(Some("")), "-");
    assert_eq!(safe_client(Some("a b")), "-");
    assert_eq!(safe_client(Some("a/b")), "-");
    assert_eq!(safe_client(None), "-");
}

#[test]
fn stored_origin_round_trips_per_record_type() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V22 applies");
    db.batch_execute(include_str!(
        "../../../migrations/V27__action_origin_names.sql"
    ))
    .expect("V27 applies");
    let origin = WriteOrigin {
        channel: "mcp".to_string(),
        credential_type: "mcp_oauth".to_string(),
        client: "client-1".to_string(),
        actor: "unverified".to_string(),
        names: ActorNames::default(),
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
        &WriteOrigin::unknown(),
        "2026-12-05T00:00:01Z",
    )
    .expect("report origin stored under its own type");

    assert_eq!(
        load_origin(&mut db, RecordType::Run, "run-1").unwrap(),
        Some(origin)
    );
    assert_eq!(
        load_origin(&mut db, RecordType::Report, "run-1").unwrap(),
        Some(WriteOrigin::unknown())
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
    db.batch_execute(include_str!(
        "../../../migrations/V27__action_origin_names.sql"
    ))
    .expect("V27 applies");
    let mut bad = WriteOrigin::unknown();
    bad.channel = "sms".to_string();
    assert!(insert_origin(&mut db, RecordType::Report, "r-1", "u", &bad, "t").is_err());
}

#[test]
fn mcp_channel_is_agent_and_ui_or_api_is_person() {
    assert_eq!(super::action_origin::actor_via("mcp"), Some("agent"));
    assert_eq!(super::action_origin::actor_via("ui"), Some("person"));
    assert_eq!(super::action_origin::actor_via("api"), Some("person"));
}

#[test]
fn unknown_channel_has_no_actor_kind() {
    assert_eq!(super::action_origin::actor_via("unknown"), None);
}

#[test]
fn run_actor_fields_carry_via_and_leave_display_name_null() {
    let fields = crate::modules::api::run_response::RunActorFields::new((
        Some(crate::modules::api::action_origin_read::RecordActor {
            subject: "user-1".to_string(),
            via: Some("agent"),
            display_name: None,
        }),
        None,
    ));
    assert_eq!(fields.started_by.as_deref(), Some("user-1"));
    assert_eq!(fields.started_via.as_deref(), Some("agent"));
    assert_eq!(fields.started_display_name, None);
    assert_eq!(fields.reviewed_by, None);
}

#[test]
fn record_actor_display_name_follows_via() {
    let person = RecordActor {
        subject: "user-1".to_string(),
        via: Some("person"),
        display_name: Some("Dana K.".to_string()),
    };
    let agent = RecordActor {
        subject: "user-1".to_string(),
        via: Some("agent"),
        display_name: Some("Claude Code".to_string()),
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
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V23 applies");
    db.batch_execute(include_str!(
        "../../../migrations/V27__action_origin_names.sql"
    ))
    .expect("V27 applies");
    let mut origin = WriteOrigin::unknown();
    origin.channel = "mcp".to_string();
    origin.credential_type = "mcp_oauth".to_string();
    origin.client = "client-1".to_string();
    origin.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("Claude Code".to_string()),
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
    assert_eq!(actor.display_name.as_deref(), Some("Claude Code"));
}
