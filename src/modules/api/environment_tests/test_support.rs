use super::*;

pub(super) const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

pub(super) fn environment(key: &str, system_name: &str, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference"),
        system_name: Some(system_name.to_string()),
        prompt: prompt.to_string(),
    }
}

pub(super) fn run_with_environment(key: &str) -> Run {
    Run {
        environment: Some(EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference")),
        ..run_for_test()
    }
}
