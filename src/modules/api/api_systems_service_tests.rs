use super::super::service::systems_service::{
    required_system_name, required_workspace_id, system_id,
};

#[test]
fn systems_service_normalizes_persisted_system_inputs() {
    assert_eq!(
        system_id("Release Gate").expect("system id"),
        "release-gate"
    );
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
    assert!(system_id("Release_Gate").is_err());
    assert!(required_workspace_id("  ").is_err());
}
