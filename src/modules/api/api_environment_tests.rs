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

#[test]
fn manager_start_payload_leaves_execution_runtime_to_platform_configuration() {
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "prod",
            "Checkout website",
            "Run against https://app.x.com using production release-owner data.",
        )],
    };
    let flow = flow_for_test();
    let run = run_with_environment("prod");

    let payload =
        manager_start_payload(&flow, &run, &settings, &[], "https://api.fideslayer.local/")
            .expect("manager payload");

    assert!(payload.get("runtime").is_none());
    assert_eq!(payload["env"]["FIDESLAYER_SYSTEM_NAME"], "Checkout website");
    assert_eq!(
        payload["env"]["FIDESLAYER_ENVIRONMENT_SYSTEM_ID"],
        SYSTEM_ID
    );
    assert_eq!(payload["env"]["FIDESLAYER_ENVIRONMENT_KEY"], "prod");
    assert_eq!(
        payload["env"]["FIDESLAYER_API_BASE_URL"],
        "https://api.fideslayer.local"
    );
    assert_eq!(
        payload["env"]["FIDESLAYER_ARTIFACTS_S3_PREFIX"],
        format!("runs/{}", run.id)
    );
    assert!(payload["env"]["LANGSMITH_METADATA"]
        .as_str()
        .expect("metadata string")
        .contains("fideslayer_system_name"));
}
