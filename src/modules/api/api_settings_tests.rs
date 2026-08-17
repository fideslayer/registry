use std::collections::BTreeMap;

use super::*;

#[test]
fn workspace_prompt_map_round_trips_through_storage() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let settings = BTreeMap::from([
        (
            "qa".to_string(),
            "Go to https://qa.example.com.".to_string(),
        ),
        (
            "staging".to_string(),
            "Go to https://staging.example.com.".to_string(),
        ),
    ]);

    save_environment_settings_for_test(&mut db, "workspace-a", &settings).expect("save prompts");

    assert_eq!(
        load_environment_settings_for_test(&mut db, "workspace-a").expect("load prompts"),
        settings
    );
    assert!(load_environment_settings_for_test(&mut db, "workspace-b")
        .expect("separate workspace")
        .is_empty());
}

#[test]
fn workspace_prompt_map_rejects_blank_keys_and_prompts() {
    let settings = BTreeMap::from([
        (" ".to_string(), "Go to staging.".to_string()),
        ("staging".to_string(), " ".to_string()),
    ]);

    let error = validate_environment_settings_for_test(settings).expect_err("invalid map");

    assert!(error.to_string().contains("environment key is required"));
    assert!(error.to_string().contains("environment prompt is required"));
}

#[test]
fn workspace_prompt_map_normalizes_literal_entries() {
    let settings = BTreeMap::from([(
        " prod ".to_string(),
        "  Go to production checkout.  ".to_string(),
    )]);

    assert_eq!(
        validate_environment_settings_for_test(settings).expect("valid map"),
        BTreeMap::from([("prod".to_string(), "Go to production checkout.".to_string(),)])
    );
}
