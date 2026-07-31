use super::*;

#[test]
fn environment_settings_round_trip_through_server_storage() {
    let db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    init_db_for_test(&db).expect("schema init");

    let defaults = load_environment_settings_for_test(&db).expect("default settings");
    assert!(defaults.environments.contains_key("staging"));
    assert!(defaults.environments.contains_key("prod"));

    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "qa".to_string(),
        FlowEnvironment {
            system_name: Some("Marketing website".to_string()),
            runtime: EnvironmentRuntime::default(),
            initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    save_environment_settings_for_test(&db, &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&db).expect("load settings");

    assert_eq!(loaded, settings);
    assert_eq!(
        loaded.environments["qa"].system_name.as_deref(),
        Some("Marketing website")
    );
}

#[test]
fn environment_settings_reject_blank_keys_and_prompts() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        " ".to_string(),
        FlowEnvironment {
            system_name: None,
            runtime: EnvironmentRuntime::default(),
            initial_prompt: "Run against staging.".to_string(),
        },
    );
    environments.insert(
        "staging".to_string(),
        FlowEnvironment {
            system_name: None,
            runtime: EnvironmentRuntime::default(),
            initial_prompt: " ".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    let error = validate_environment_settings_for_test(settings).expect_err("invalid settings");

    assert!(error.to_string().contains("environment key is required"));
    assert!(error.to_string().contains("initial_prompt is required"));
}
