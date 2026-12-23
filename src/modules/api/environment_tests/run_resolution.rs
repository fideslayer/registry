use super::*;

fn shared_environment(key: &str, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse_scoped(None, key).expect("shared reference"),
        system_name: None,
        prompt: prompt.to_string(),
    }
}

#[test]
fn run_prefers_its_system_list_over_the_shared_list() {
    let settings = EnvironmentSettings {
        environments: vec![
            environment("prod", "Checkout website", "System production prompt."),
            shared_environment("prod", "Shared production prompt."),
        ],
    };

    let task = startup_task(
        &flow_for_test(),
        &run_with_environment("prod"),
        &settings,
        &[],
    );

    assert_eq!(task["environment_prompt"], "System production prompt.");
}

#[test]
fn run_uses_the_shared_list_when_its_system_has_no_entries() {
    let other_system = DeploymentEnvironment {
        reference: EnvironmentRef::parse("00000000-0000-0000-0000-000000000009", "staging")
            .expect("other system reference"),
        system_name: Some("Other website".to_string()),
        prompt: "Other system staging prompt.".to_string(),
    };
    let settings = EnvironmentSettings {
        environments: vec![other_system, shared_environment("qa", "Shared QA prompt.")],
    };

    let task = startup_task(
        &flow_for_test(),
        &run_with_environment("qa"),
        &settings,
        &[],
    );

    assert_eq!(task["environment_prompt"], "Shared QA prompt.");
    assert_eq!(task["environment_system_id"], SYSTEM_ID);
    assert_eq!(task["environment_key"], "qa");
}

#[test]
fn run_does_not_fall_back_to_shared_when_its_system_has_entries() {
    let settings = EnvironmentSettings {
        environments: vec![
            environment("staging", "Checkout website", "System staging prompt."),
            shared_environment("qa", "Shared QA prompt."),
        ],
    };

    let task = startup_task(
        &flow_for_test(),
        &run_with_environment("qa"),
        &settings,
        &[],
    );

    assert!(task["environment_prompt"].is_null());
}
