#[test]
fn environment_ref_serializes_its_system_scope_and_key() {
    let reference = super::EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
        .expect("valid environment reference");

    assert_eq!(
        reference.scoped_system_id(),
        Some("00000000-0000-0000-0000-000000000001")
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

#[test]
fn shared_environment_reference_serializes_a_null_system_id() {
    let reference =
        super::EnvironmentRef::parse_scoped(None, "prod").expect("valid shared reference");

    assert_eq!(reference.scoped_system_id(), None);
    assert_eq!(
        serde_json::to_value(&reference).expect("serialize"),
        serde_json::json!({ "system_id": null, "key": "prod" })
    );
    assert!(super::EnvironmentRef::parse_scoped(Some("not-a-uuid".to_string()), "prod").is_err());
}
