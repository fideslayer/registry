use super::*;

#[test]
fn startup_task_uses_selected_workspace_environment_prompt() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        SystemEnvironment {
            system_id: None,
            system_name: Some("Checkout website".to_string()),
            prompt: "Run against https://app.x.com using production release-owner data."
                .to_string(),
        },
    );
    environments.insert(
        "staging".to_string(),
        SystemEnvironment {
            system_id: None,
            system_name: Some("Checkout website".to_string()),
            prompt: "Run against https://stg.x.com using staging seeded data.".to_string(),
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
    assert!(task.get("site_url").is_none());
    assert!(task.get("environment_runtime").is_none());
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
        SystemEnvironment {
            system_id: None,
            system_name: Some("Marketing website".to_string()),
            prompt: "Run against https://qa.example.com as a workspace-managed target.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = flow_for_test();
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
}

#[test]
fn workspace_environment_prompt_is_first_class_target_context() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "qa".to_string(),
        SystemEnvironment {
            system_id: None,
            system_name: Some("Marketing website".to_string()),
            prompt: "Use seeded QA data for signup coverage.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("qa".to_string()),
        ..run_for_test()
    };

    let task = startup_task(&flow, &run, &settings);

    assert_eq!(
        task["prompt"],
        "Use seeded QA data for signup coverage.\n\nVerify checkout"
    );
}

#[test]
fn manager_start_payload_leaves_execution_runtime_to_platform_configuration() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        SystemEnvironment {
            system_id: None,
            system_name: Some("Checkout website".to_string()),
            prompt: "Run against https://app.x.com using production release-owner data."
                .to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("prod".to_string()),
        ..run_for_test()
    };

    let payload = manager_start_payload(&flow, &run, &settings, "https://api.fideslayer.local/")
        .expect("manager payload");

    assert!(payload.get("runtime").is_none());
    assert_eq!(payload["env"]["FIDESLAYER_SYSTEM_NAME"], "Checkout website");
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

#[test]
fn manager_start_payload_omits_unresolved_optional_environment_values() {
    let settings = EnvironmentSettings {
        environments: std::collections::BTreeMap::new(),
    };
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("local".to_string()),
        ..run_for_test()
    };

    let payload = manager_start_payload(&flow, &run, &settings, "https://api.fideslayer.local/")
        .expect("manager payload");
    let env = payload["env"].as_object().expect("environment object");

    assert!(!env.contains_key("FIDESLAYER_SYSTEM_NAME"));
    assert_eq!(env["FIDESLAYER_ENVIRONMENT_KEY"], "local");
    assert!(env.values().all(serde_json::Value::is_string));
}
