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

#[test]
fn environment_ref_serializes_its_system_scope_and_key() {
    let reference = super::EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
        .expect("valid environment reference");

    assert_eq!(
        reference.system_id(),
        "00000000-0000-0000-0000-000000000001"
    );
    assert_eq!(
        serde_json::to_value(&reference).expect("serialize"),
        serde_json::json!({
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        })
    );
    assert!(super::EnvironmentRef::parse("not-a-uuid", "staging").is_err());
}
