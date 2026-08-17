use std::collections::BTreeMap;

use super::*;

#[test]
fn startup_task_uses_selected_workspace_prompt() {
    let settings = BTreeMap::from([(
        "staging".to_string(),
        "Run against https://staging.example.com with seeded data.".to_string(),
    )]);
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("staging".to_string()),
        ..run_for_test()
    };

    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["environment_key"], "staging");
    assert_eq!(
        task["environment_prompt"],
        "Run against https://staging.example.com with seeded data."
    );
    assert_eq!(
        task["prompt"],
        "Run against https://staging.example.com with seeded data.\n\nVerify checkout"
    );
    assert!(task.get("system_name").is_none());
    assert!(task.get("environment_runtime").is_none());
}

#[test]
fn manager_start_payload_keeps_prompt_target_separate_from_execution_placement() {
    let settings = BTreeMap::from([(
        "prod".to_string(),
        "Run against https://app.example.com.".to_string(),
    )]);
    let flow = flow_for_test();
    let run = Run {
        environment_key: Some("prod".to_string()),
        ..run_for_test()
    };

    let payload = manager_start_payload(&flow, &run, &settings, "https://api.fideslayer.local/")
        .expect("manager payload");

    assert!(payload.get("runtime").is_none());
    assert_eq!(payload["env"]["FIDESLAYER_ENVIRONMENT_KEY"], "prod");
    assert_eq!(
        payload["env"]["FIDESLAYER_API_BASE_URL"],
        "https://api.fideslayer.local"
    );
    assert!(!payload["env"]
        .as_object()
        .expect("environment")
        .contains_key("FIDESLAYER_SYSTEM_NAME"));
}
