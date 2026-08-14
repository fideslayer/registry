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
    })
    .expect("system construction");

    assert!(system.id.starts_with("sys_"));
    assert_eq!(system.name, "Release Gate");
    assert_eq!(system.workspace_id, "workspace-private");
}

#[test]
fn systems_service_generates_opaque_system_ids() {
    let first = system_id();
    let second = system_id();

    assert!(first.starts_with("sys_"));
    assert!(second.starts_with("sys_"));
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
