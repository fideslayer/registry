use super::*;
use crate::modules::api::service::flows_route_service::SystemAccessPolicy;

#[test]
fn startup_task_uses_selected_workspace_environment_initial_prompt() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        FlowEnvironment {
            system_name: Some("Checkout website".to_string()),
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against https://app.x.com using production release-owner data."
                .to_string(),
        },
    );
    environments.insert(
        "staging".to_string(),
        FlowEnvironment {
            system_name: Some("Checkout website".to_string()),
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against https://stg.x.com using staging seeded data.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("staging".to_string()),
        ..run_for_test()
    };

    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["environment_key"], "staging");
    assert_eq!(task["system_name"], "Checkout website");
    assert_eq!(
        task["environment_prompt"],
        "Run against https://stg.x.com using staging seeded data."
    );
    assert_eq!(task["site_url"], "https://stg.x.com");
    assert_eq!(task["environment_runtime"], "kubernetes");
    assert_eq!(
        task["prompt"],
        "Run against https://stg.x.com using staging seeded data.\n\nVerify checkout"
    );
}

#[test]
fn startup_task_does_not_need_flow_owned_environments() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "qa".to_string(),
        FlowEnvironment {
            system_name: Some("Marketing website".to_string()),
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against https://qa.example.com as a workspace-managed target."
                .to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = Flow {
        environments: std::collections::BTreeMap::new(),
        site_url: String::new(),
        ..flow_for_test()
    };
    let run = Run {
        environment_key: Some("qa".to_string()),
        ..run_for_test()
    };

    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["environment_key"], "qa");
    assert_eq!(task["system_name"], "Marketing website");
    assert_eq!(
        task["prompt"],
        "Run against https://qa.example.com as a workspace-managed target.\n\nVerify checkout"
    );
    assert_eq!(task["site_url"], "https://qa.example.com");
}

#[test]
fn manager_start_payload_always_uses_kubernetes_runtime() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        FlowEnvironment {
            system_name: Some("Checkout website".to_string()),
            initial_prompt: "Run against https://app.x.com using production release-owner data."
                .to_string(),
            runtime: EnvironmentRuntime::Docker,
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("prod".to_string()),
        ..run_for_test()
    };

    let payload = manager_start_payload(&flow, &run, &settings).expect("manager payload");

    assert_eq!(payload["runtime"], "kubernetes");
    assert_eq!(payload["env"]["STARTUP_SYSTEM_NAME"], "Checkout website");
    assert!(payload["env"]["LANGSMITH_METADATA"]
        .as_str()
        .expect("metadata string")
        .contains("startup_system_name"));
    assert_eq!(payload["env"]["STARTUP_ENVIRONMENT_KEY"], "prod");
}
