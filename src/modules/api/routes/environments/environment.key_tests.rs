#[test]
fn environment_key_is_a_transparent_validated_identifier() {
    let key = super::EnvironmentKey::parse("staging").expect("valid environment key");

    assert_eq!(key.as_str(), "staging");
    assert_eq!(
        serde_json::to_string(&key).expect("serialize"),
        "\"staging\""
    );
    assert!(super::EnvironmentKey::parse("  ").is_err());
    assert!(serde_json::from_str::<super::EnvironmentKey>("\" \"").is_err());
}
