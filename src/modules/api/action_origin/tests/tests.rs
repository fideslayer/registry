use super::action_origin::{ActorNames, RecordType, WriteOrigin, safe_client};
use super::action_origin_read::load_origin;
use super::action_origin_actor_read::{RecordActor, load_record_actor};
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
fn origin_equality_ignores_display_names() {
    let mut named = WriteOrigin::unknown();
    named.names = ActorNames {
        subject: Some("Dana K.".to_string()),
        client: Some("FidesLayer".to_string()),
    };
    assert_eq!(named, WriteOrigin::unknown());
    let mut other = WriteOrigin::unknown();
    other.client = "client-1".to_string();
    assert_ne!(other, WriteOrigin::unknown());
}
