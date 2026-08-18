use super::*;

const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";

fn environment(key: &str, system_name: Option<&str>, prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse(SYSTEM_ID, key).expect("environment reference"),
        system_name: system_name.map(ToString::to_string),
        prompt: prompt.to_string(),
    }
}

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
        "system_name": "Checkout website",
        "prompt": "Run checkout staging.",
        "access_policy": { "workspace_id": "legacy" }
    }))
    .expect("environment contract");

    assert_eq!(environment.reference.system_id(), SYSTEM_ID);
    assert_eq!(environment.system_name.as_deref(), Some("Checkout website"));
    let serialized = serde_json::to_value(environment).expect("serialize environment");
    assert!(serialized.get("access_policy").is_none());
}

#[test]
fn environment_settings_round_trip_through_server_storage() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let system_id = uuid::Uuid::parse_str(SYSTEM_ID).expect("system UUID");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &system_id,
            &"Marketing website",
            &"default",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "qa",
            Some("Marketing website"),
            "Go to https://qa.x.com with shared QA data.",
        )],
    };

    save_environment_settings_for_test(&mut db, &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&mut db).expect("load settings");

    assert_eq!(loaded, settings);
    assert_eq!(
        loaded.environments[0].system_name.as_deref(),
        Some("Marketing website")
    );
}

#[test]
fn environment_settings_reject_blank_prompts() {
    let settings = EnvironmentSettings {
        environments: vec![environment("staging", None, " ")],
    };

    let error = validate_environment_settings_for_test(settings).expect_err("invalid settings");

    assert!(error.to_string().contains("prompt is required"));
}

#[test]
fn environment_settings_normalize_run_prompt() {
    let settings = EnvironmentSettings {
        environments: vec![environment(
            "prod",
            Some("Checkout website"),
            "  Go to production checkout.  ",
        )],
    };

    let normalized = validate_environment_settings_for_test(settings).expect("valid settings");

    assert_eq!(
        normalized.environments[0].prompt,
        "Go to production checkout."
    );
}
