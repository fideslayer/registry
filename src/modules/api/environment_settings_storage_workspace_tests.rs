use super::*;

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
