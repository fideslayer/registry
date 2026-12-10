use super::*;

#[test]
fn environment_settings_ignore_legacy_json_projection() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    db.execute(
        "INSERT INTO settings (key, data) VALUES ($1, $2)",
        &[
            &"environment_settings",
            &r#"{"environments":{"qa":{"system_id":null,"initial_prompt":"Legacy prompt."}}}"#,
        ],
    )
    .expect("legacy projection");

    let loaded = load_environment_settings_for_test(&mut db, "default").expect("load settings");

    assert_eq!(loaded.environments.len(), 0);
}
