use super::*;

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

    save_environment_settings_for_test(&mut db, "default", &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&mut db, "default").expect("load settings");

    assert_eq!(loaded, settings);
    assert_eq!(
        loaded.environments[0].system_name.as_deref(),
        Some("Marketing website")
    );
}

#[test]
fn system_save_keeps_existing_shared_rows() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000002").expect("system UUID"),
            &"Checkout website",
            &"default",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");
    db.execute(
        "INSERT INTO shared_environments (workspace_id, environment_key, initial_prompt, created_at) VALUES ($1, $2, $3, $4)",
        &[&"default", &"prod", &"Shared production.", &"2026-01-01T00:00:00Z"],
    )
    .expect("seed shared row");
    let settings = EnvironmentSettings {
        environments: vec![DeploymentEnvironment {
            reference: EnvironmentRef::parse("00000000-0000-0000-0000-000000000002", "qa")
                .expect("system reference"),
            system_name: None,
            prompt: "Go to qa.".to_string(),
        }],
    };

    save_environment_settings_for_test(&mut db, "default", &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&mut db, "default").expect("load settings");

    assert!(loaded.environments.iter().any(|environment| {
        environment.reference.scoped_system_id().is_none()
            && environment.reference.key().as_str() == "prod"
    }));
}

#[test]
fn shared_environments_stay_in_the_workspace_that_saved_them() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let shared = EnvironmentSettings {
        environments: vec![DeploymentEnvironment {
            reference: EnvironmentRef::parse_scoped(None, "prod").expect("shared reference"),
            system_name: None,
            prompt: "Use production.".to_string(),
        }],
    };

    save_environment_settings_for_test(&mut db, "ws-a", &shared).expect("save workspace a");

    let own = load_environment_settings_for_test(&mut db, "ws-a").expect("load workspace a");
    let other = load_environment_settings_for_test(&mut db, "ws-b").expect("load workspace b");
    assert_eq!(own, shared);
    assert_eq!(other.environments, Vec::<DeploymentEnvironment>::new());
}

#[test]
fn system_rows_stay_in_the_workspace_that_saved_them() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let own_system = uuid::Uuid::parse_str(SYSTEM_ID).expect("system UUID");
    let other_system = uuid::Uuid::from_u128(2);
    for (id, name, workspace) in [
        (own_system, "Own system", "ws-a"),
        (other_system, "Other system", "ws-b"),
    ] {
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
            &[&id, &name, &workspace, &"2026-01-01T00:00:00Z"],
        )
        .expect("seed system");
    }
    let saved_for = |system: uuid::Uuid, name: &str| EnvironmentSettings {
        environments: vec![DeploymentEnvironment {
            reference: EnvironmentRef::parse(system.to_string(), "qa").expect("reference"),
            system_name: Some(name.to_string()),
            prompt: format!("Test {name}."),
        }],
    };
    let own = saved_for(own_system, "Own system");
    let other = saved_for(other_system, "Other system");

    save_environment_settings_for_test(&mut db, "ws-a", &own).expect("save workspace a");
    save_environment_settings_for_test(&mut db, "ws-b", &other).expect("save workspace b");

    assert_eq!(
        load_environment_settings_for_test(&mut db, "ws-a").expect("load workspace a"),
        own
    );
    assert_eq!(
        load_environment_settings_for_test(&mut db, "ws-b").expect("load workspace b"),
        other
    );
}
