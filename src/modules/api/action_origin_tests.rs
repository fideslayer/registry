use super::action_origin::{safe_client, RecordType, WriteOrigin};
use super::action_origin_store::{insert_origin, load_origin};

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
    let origin = WriteOrigin {
        channel: "mcp".to_string(),
        credential_type: "mcp_oauth".to_string(),
        client: "client-1".to_string(),
        actor: "unverified".to_string(),
    };
    insert_origin(&mut db, RecordType::Run, "run-1", "user-1", &origin, "2026-12-05T00:00:00Z")
        .expect("run origin stored");
    insert_origin(&mut db, RecordType::RunReview, "run-1", "user-1", &WriteOrigin::unknown(), "2026-12-05T00:00:01Z")
        .expect("review origin stored under its own type");

    assert_eq!(load_origin(&mut db, RecordType::Run, "run-1").unwrap(), Some(origin));
    assert_eq!(
        load_origin(&mut db, RecordType::RunReview, "run-1").unwrap(),
        Some(WriteOrigin::unknown())
    );
    assert_eq!(load_origin(&mut db, RecordType::Report, "run-1").unwrap(), None);
}

#[test]
fn table_rejects_values_outside_the_contract() {
    let mut db = test_database();
    db.batch_execute(include_str!("../../../migrations/V23__action_origins.sql"))
        .expect("V22 applies");
    let mut bad = WriteOrigin::unknown();
    bad.channel = "sms".to_string();
    assert!(insert_origin(&mut db, RecordType::Report, "r-1", "u", &bad, "t").is_err());
}

#[test]
fn gateway_principal_facts_are_copied_and_stay_unverified() {
    let principal = super::service::mcp_context::GatewayPrincipal {
        user_id: "user-1".to_string(),
        workspace_id: "workspace-main".to_string(),
        channel: "mcp",
        credential_type: "mcp_oauth",
        client: "client-1".to_string(),
        actor: "unverified",
    };
    let origin = WriteOrigin::from_gateway(&principal);
    assert_eq!(origin.channel, "mcp");
    assert_eq!(origin.credential_type, "mcp_oauth");
    assert_eq!(origin.client, "client-1");
    assert_eq!(origin.actor, "unverified");
}
