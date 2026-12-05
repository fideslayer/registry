use super::*;
use crate::modules::api::service::EnvironmentRef;

const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";
const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000002";

fn environment(system_id: Option<&str>, key: &str, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse_scoped(system_id.map(str::to_string), key)
            .expect("environment reference"),
        system_name: None,
        prompt: prompt.to_string(),
    }
}

#[test]
fn imported_environment_does_not_conflict_with_a_shared_entry_of_the_same_key() {
    let mut environments = vec![environment(None, "prod", "Shared production prompt.")];

    merge_imported_environment(
        &mut environments,
        &environment(Some(SYSTEM_ID), "prod", "System production prompt."),
    )
    .expect("shared entries are not owned by any System");

    assert_eq!(environments.len(), 2);
}

#[test]
fn imported_environment_still_conflicts_with_another_systems_entry() {
    let mut environments = vec![environment(Some(OTHER_SYSTEM_ID), "prod", "Other prompt.")];

    let error = merge_imported_environment(
        &mut environments,
        &environment(Some(SYSTEM_ID), "prod", "System production prompt."),
    )
    .expect_err("ownership must not transfer");

    assert!(matches!(error, ApiError::Conflict(_)));
}
