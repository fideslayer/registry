use super::*;

const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

fn environment(key: &str, system_name: &str, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference"),
        system_name: Some(system_name.to_string()),
        prompt: prompt.to_string(),
    }
}

fn run_with_environment(key: &str) -> Run {
    Run {
        environment: Some(EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference")),
        ..run_for_test()
    }
}

#[test]
fn startup_task_uses_selected_workspace_environment_prompt() {
    let settings = EnvironmentSettings {
        environments: vec![
            environment(
                "prod",
                "Checkout website",
                "Run against https://app.x.com using production release-owner data.",
            ),
            environment(
                "staging",
                "Checkout website",
                "Run against https://stg.x.com using staging seeded data.",
            ),
        ],
    };
    let flow = flow_for_test();
    let run = run_with_environment("staging");

    let task = startup_task(&flow, &run, &settings, &[]);

    assert_eq!(task["environment_key"], "staging");
    assert_eq!(task["environment_system_id"], SYSTEM_ID);
    assert_eq!(task["system_name"], "Checkout website");
    assert_eq!(
        task["environment_prompt"],
        "Run against https://stg.x.com using staging seeded data."
    );
    assert!(task.get("site_url").is_none());
    assert!(task.get("environment_runtime").is_none());
    assert_eq!(
        task["prompt"],
        "Run against https://stg.x.com using staging seeded data.\n\nVerify checkout"
    );
}

#[test]
fn startup_task_does_not_need_flow_owned_environments() {
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "qa",
            "Marketing website",
            "Run against https://qa.example.com as a workspace-managed target.",
        )],
    };
    let flow = flow_for_test();
    let run = run_with_environment("qa");

    let task = startup_task(&flow, &run, &settings, &[]);

    assert_eq!(task["environment_key"], "qa");
    assert_eq!(task["system_name"], "Marketing website");
    assert_eq!(
        task["prompt"],
        "Run against https://qa.example.com as a workspace-managed target.\n\nVerify checkout"
    );
}

#[test]
fn workspace_environment_prompt_is_first_class_target_context() {
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "qa",
            "Marketing website",
            "Use seeded QA data for signup coverage.",
        )],
    };
    let flow = flow_for_test();
    let run = run_with_environment("qa");

    let task = startup_task(&flow, &run, &settings, &[]);

    assert_eq!(
        task["prompt"],
        "Use seeded QA data for signup coverage.\n\nVerify checkout"
    );
}
