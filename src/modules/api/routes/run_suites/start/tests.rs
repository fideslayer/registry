use super::scoped_environment_system_id;
use crate::modules::api::service::EnvironmentRef;

#[test]
fn module_path_is_non_empty() {
    assert_ne!(module_path!(), "");
}

#[test]
fn start_rejects_a_shared_environment_without_a_system_id() {
    let reference = EnvironmentRef::parse_scoped(None, "prod").expect("shared reference");

    let error = scoped_environment_system_id(&reference)
        .expect_err("shared environments cannot start a run suite");

    assert!(error.to_string().contains("system_id is required"));
}

#[test]
fn start_returns_the_system_id_of_a_scoped_environment() {
    let reference = EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
        .expect("environment reference");

    let system_id = scoped_environment_system_id(&reference).expect("scoped system id");

    assert_eq!(system_id, "00000000-0000-0000-0000-000000000001");
}
