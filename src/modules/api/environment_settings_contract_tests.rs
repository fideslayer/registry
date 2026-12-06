use super::*;

#[test]
fn environment_settings_allow_same_key_for_distinct_systems() {
    let settings = EnvironmentSettings {
        environments: vec![
            environment("staging", Some("First system"), "First staging target"),
            DeploymentEnvironment {
                reference: EnvironmentRef::parse("00000000-0000-0000-0000-000000000002", "staging")
                    .expect("second reference"),
                system_name: None,
                prompt: "Second staging target".to_string(),
            },
        ],
    };

    assert_eq!(settings.environments.len(), 2);
}

#[test]
fn database_url_defaults_to_the_registry_postgres_service() {
    assert_eq!(
        database_url(None),
        "postgresql://fideslayer_api:fideslayer_api@api-postgres:5432/fideslayer_registry"
    );
}

#[test]
fn environment_contract_keeps_system_identity_separate_from_display_name() {
    let environment: DeploymentEnvironment = serde_json::from_value(serde_json::json!({
        "reference": { "system_id": SYSTEM_ID, "key": "staging" },
        "system_name": "Checkout website", "prompt": "Run checkout staging.",
        "access_policy": { "workspace_id": "legacy" }
    }))
    .expect("environment contract");

    assert_eq!(environment.reference.scoped_system_id(), Some(SYSTEM_ID));
    assert_eq!(environment.system_name.as_deref(), Some("Checkout website"));
    let serialized = serde_json::to_value(environment).expect("serialize environment");
    assert!(serialized.get("access_policy").is_none());
}

#[test]
fn environment_settings_reject_duplicate_shared_keys() {
    let shared = |prompt: &str| DeploymentEnvironment {
        reference: EnvironmentRef::parse_scoped(None, "prod").expect("shared reference"),
        system_name: None,
        prompt: prompt.to_string(),
    };
    let settings = EnvironmentSettings {
        environments: vec![shared("First"), shared("Second")],
    };

    let error = validate_environment_settings_for_test(settings).expect_err("duplicate shared key");

    assert!(error
        .to_string()
        .contains("shared environment 'prod' is duplicated"));
}

#[test]
fn environment_settings_reject_blank_prompts() {
    let settings = EnvironmentSettings {
        environments: vec![environment("staging", None, " ")],
    };

    let error = validate_environment_settings_for_test(settings).expect_err("invalid settings");

    assert!(error.to_string().contains("prompt is required"));
}
