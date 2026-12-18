use super::*;

pub(super) const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

pub(super) fn environment(
    key: &str,
    system_name: Option<&str>,
    prompt: &str,
) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference"),
        system_name: system_name.map(ToString::to_string),
        prompt: prompt.to_string(),
    }
}
