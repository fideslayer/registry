use super::*;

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

#[test]
fn manager_start_payload_omits_optional_environment_values() {
    let flow = flow_for_test();
    let run = run_for_test();

    let payload = manager_start_payload(
        &flow,
        &run,
        &EnvironmentSettings::default(),
        &[],
        "https://api.fideslayer.local",
    )
    .expect("manager payload");
    let env = payload["env"].as_object().expect("manager env object");

    assert!(env.values().all(serde_json::Value::is_string));
    assert!(!env.contains_key("FIDESLAYER_SYSTEM_NAME"));
    assert!(!env.contains_key("FIDESLAYER_ENVIRONMENT_SYSTEM_ID"));
    assert!(!env.contains_key("FIDESLAYER_ENVIRONMENT_KEY"));
}
