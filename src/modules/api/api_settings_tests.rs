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
            initial_prompt: "Run against https://qa.x.com with shared QA data.".to_string(),
        },
    );
    let settings = EnvironmentSettings { environments };

    save_environment_settings_for_test(&db, &settings).expect("save settings");
    let loaded = load_environment_settings_for_test(&db).expect("load settings");

    assert_eq!(loaded, settings);
}
