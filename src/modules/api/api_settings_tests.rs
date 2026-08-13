use super::*;
use crate::modules::api::service::flows_route_service::access_policy::{
    can_access_system, SystemAccessGrant, SystemAccessPolicy, SystemAction, SystemPrincipal,
};
use std::collections::BTreeMap;

#[test]
fn database_url_defaults_to_the_registry_postgres_service() {
    assert_eq!(
        database_url(None),
        "postgresql://fideslayer_api:fideslayer_api@api-postgres:5432/fideslayer_registry"
    );
}

#[test]
fn environment_contract_uses_stable_system_id_separate_from_display_name() {
    let environment: FlowEnvironment = serde_json::from_value(serde_json::json!({
        "system_id": "checkout",
        "system_name": "Checkout website",
        "initial_prompt": "Run checkout staging."
    }))
    .expect("environment contract");

    assert_eq!(environment.system_id.as_deref(), Some("checkout"));
    assert_eq!(environment.system_name.as_deref(), Some("Checkout website"));
}

#[test]
fn environment_settings_round_trip_through_server_storage() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");

    let defaults = load_environment_settings_for_test(&mut db).expect("default settings");
    assert!(defaults.environments.contains_key("staging"));
    assert!(defaults.environments.contains_key("prod"));

    let mut environments = std::collections::BTreeMap::new();
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &"marketing",
            &"Marketing website",
            &"default",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");
    environments.insert(
        "qa".to_string(),
        FlowEnvironment {
            system_id: Some("marketing".to_string()),
            system_name: Some("Marketing website".to_string()),
            site_url: None,
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    save_environment_settings_for_test(&mut db, &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&mut db).expect("load settings");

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
            system_id: Some("marketing".to_string()),
            system_name: None,
            site_url: None,
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against staging.".to_string(),
        },
    );
    environments.insert(
        "staging".to_string(),
        FlowEnvironment {
            system_id: Some("marketing".to_string()),
            system_name: None,
            site_url: None,
            runtime: EnvironmentRuntime::default(),
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: " ".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    let error = validate_environment_settings_for_test(settings).expect_err("invalid settings");

    assert!(error.to_string().contains("environment key is required"));
    assert!(error.to_string().contains("initial_prompt is required"));
}

#[test]
fn environment_settings_preserve_internal_runtime_selection() {
    let mut environments = std::collections::BTreeMap::new();
    environments.insert(
        "prod".to_string(),
        FlowEnvironment {
            system_id: Some("marketing".to_string()),
            system_name: Some("Checkout website".to_string()),
            site_url: Some("https://app.example.com".to_string()),
            runtime: EnvironmentRuntime::Ecs,
            access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            initial_prompt: "Run against production checkout.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    let normalized = validate_environment_settings_for_test(settings).expect("valid settings");

    assert_eq!(
        normalized.environments["prod"].runtime,
        EnvironmentRuntime::Ecs
    );
}

#[test]
fn system_access_policy_allows_actions_from_matching_attributes() {
    let environment = FlowEnvironment {
        system_id: Some("marketing".to_string()),
        system_name: Some("Marketing website".to_string()),
        site_url: None,
        runtime: EnvironmentRuntime::default(),
        initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        access_policy: Some(SystemAccessPolicy::default_for_workspace("workspace-1")),
    };
    let admin = SystemPrincipal::new("ofek", "workspace-1", [("system_role", "admin")]);
    let editor = SystemPrincipal::new("release-owner", "workspace-1", [("system_role", "editor")]);
    let runner = SystemPrincipal::new("qa-runner", "workspace-1", [("system_role", "runner")]);
    let viewer = SystemPrincipal::new("stakeholder", "workspace-1", [("system_role", "viewer")]);

    assert!(can_access_system(
        &environment,
        SystemAction::ManageAccess,
        &admin
    ));
    assert!(can_access_system(
        &environment,
        SystemAction::ManageEnvironments,
        &editor
    ));
    assert!(can_access_system(
        &environment,
        SystemAction::TriggerRun,
        &runner
    ));
    assert!(can_access_system(
        &environment,
        SystemAction::ViewSystem,
        &viewer
    ));

    assert!(!can_access_system(
        &environment,
        SystemAction::EditSystem,
        &runner
    ));
    assert!(!can_access_system(
        &environment,
        SystemAction::TriggerRun,
        &viewer
    ));
}

#[test]
fn system_access_policy_denies_unknown_or_cross_workspace_principals() {
    let environment_without_policy = FlowEnvironment {
        system_id: Some("marketing".to_string()),
        system_name: Some("Marketing website".to_string()),
        site_url: None,
        runtime: EnvironmentRuntime::default(),
        initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        access_policy: None,
    };
    let release_admin = SystemPrincipal::new("ofek", "workspace-1", [("system_role", "admin")]);
    assert!(!can_access_system(
        &environment_without_policy,
        SystemAction::ViewSystem,
        &release_admin
    ));

    let mut required = BTreeMap::new();
    required.insert("team".to_string(), "release".to_string());
    let mut grants = BTreeMap::new();
    grants.insert(
        SystemAction::ViewSystem,
        vec![SystemAccessGrant { required }],
    );
    let environment = FlowEnvironment {
        system_id: Some("marketing".to_string()),
        system_name: Some("Marketing website".to_string()),
        site_url: None,
        runtime: EnvironmentRuntime::default(),
        initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        access_policy: Some(SystemAccessPolicy {
            workspace_id: "workspace-1".to_string(),
            grants,
        }),
    };
    let missing_team = SystemPrincipal::new("no-team", "workspace-1", [("system_role", "viewer")]);
    let wrong_workspace = SystemPrincipal::new("outsider", "workspace-2", [("team", "release")]);

    assert!(!can_access_system(
        &environment,
        SystemAction::ViewSystem,
        &missing_team
    ));
    assert!(!can_access_system(
        &environment,
        SystemAction::ViewSystem,
        &wrong_workspace
    ));
}
