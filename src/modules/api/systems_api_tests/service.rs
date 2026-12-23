use super::super::{
    service::systems_service::{
        required_system_name, required_workspace_id, system_for_create_request, system_id,
    },
    service_tests::CreateSystemRequest,
};

#[test]
fn systems_service_constructs_a_normalized_system_from_create_request() {
    let system = system_for_create_request(&CreateSystemRequest {
        name: " Release Gate ".to_string(),
        workspace_id: " workspace-private ".to_string(),
        approval_scope: None,
    })
    .expect("system construction");

    assert_eq!(
        uuid::Uuid::parse_str(&system.id)
            .expect("canonical UUID system id")
            .to_string(),
        system.id
    );
    assert_eq!(system.name, "Release Gate");
    assert_eq!(system.workspace_id, "workspace-private");
}

#[test]
fn systems_service_generates_canonical_uuid_system_ids() {
    let first = system_id();
    let second = system_id();

    assert_eq!(
        uuid::Uuid::parse_str(&first)
            .expect("first UUID")
            .to_string(),
        first
    );
    assert_eq!(
        uuid::Uuid::parse_str(&second)
            .expect("second UUID")
            .to_string(),
        second
    );
    assert_ne!(first, second);
}

#[test]
fn systems_service_normalizes_persisted_system_inputs() {
    assert_eq!(
        required_system_name(" Release Gate ").expect("system name"),
        "Release Gate"
    );
    assert_eq!(
        required_workspace_id(" workspace-private ").expect("workspace id"),
        "workspace-private"
    );
}

#[test]
fn systems_service_rejects_invalid_persisted_system_inputs() {
    assert!(required_system_name("Release_Gate").is_err());
    assert!(required_workspace_id("  ").is_err());
}

#[test]
fn systems_service_rejects_malformed_system_ids_before_database_access() {
    assert!(super::super::service::normalized_system_id("not-a-uuid").is_err());
}
