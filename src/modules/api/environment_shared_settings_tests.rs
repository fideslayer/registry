use super::*;

fn seed_marketing_system(db: &mut postgres::Client) {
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
}

fn shared_prod(prompt: &str) -> DeploymentEnvironment {
    DeploymentEnvironment {
        reference: EnvironmentRef::parse_scoped(None, "prod").expect("shared reference"),
        system_name: None,
        prompt: prompt.to_string(),
    }
}

#[test]
fn shared_environments_round_trip_beside_system_environments() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    seed_marketing_system(&mut db);
    let settings = EnvironmentSettings {
        environments: vec![
            environment("qa", Some("Marketing website"), "Go to https://qa.x.com."),
            shared_prod("Use the shared production target."),
        ],
    };

    save_environment_settings_for_test(&mut db, &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&mut db).expect("load settings");

    assert_eq!(loaded.environments.len(), 2);
    assert!(loaded.environments.contains(&settings.environments[0]));
    assert!(loaded.environments.contains(&settings.environments[1]));
}

#[test]
fn shared_environments_survive_deletion_of_a_system() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    seed_marketing_system(&mut db);
    let settings = EnvironmentSettings {
        environments: vec![
            environment("qa", Some("Marketing website"), "Go to https://qa.x.com."),
            shared_prod("Use the shared production target."),
        ],
    };
    save_environment_settings_for_test(&mut db, &settings).expect("save settings");
    let system_id = uuid::Uuid::parse_str(SYSTEM_ID).expect("system UUID");

    db.execute(
        "UPDATE systems SET deleted_at = $1 WHERE id = $2",
        &[&"2026-01-02T00:00:00Z", &system_id],
    )
    .expect("delete system");
    let loaded = load_environment_settings_for_test(&mut db).expect("load settings");

    assert_eq!(
        loaded.environments,
        vec![shared_prod("Use the shared production target.")]
    );
}

#[test]
fn environment_settings_reject_duplicate_shared_keys() {
    let settings = EnvironmentSettings {
        environments: vec![shared_prod("First"), shared_prod("Second")],
    };

    let error = validate_environment_settings_for_test(settings).expect_err("duplicate shared key");

    assert!(error
        .to_string()
        .contains("shared environment 'prod' is duplicated"));
}
