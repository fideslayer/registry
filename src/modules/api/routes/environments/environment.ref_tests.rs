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
