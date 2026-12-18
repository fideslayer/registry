use super::*;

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
