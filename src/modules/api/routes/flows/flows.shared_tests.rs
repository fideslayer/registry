#[test]
fn flow_shared_types_have_nonzero_layouts() {
    assert!(std::mem::size_of::<super::Flow>() > 0);
    assert!(std::mem::size_of::<super::CreateFlowRequest>() > 0);
}

#[test]
fn legacy_flow_goal_deserializes_as_the_flow_skill() {
    let flow: super::Flow = serde_json::from_value(serde_json::json!({
        "id": "flow-1",
        "name": "Checkout",
        "goal": "Complete a purchase.",
        "created_at": "2026-08-17T00:00:00Z"
    }))
    .expect("legacy flow remains readable");

    assert_eq!(flow.skill, "Complete a purchase.");
}

#[test]
fn environment_is_a_prompt_target_and_ignores_legacy_execution_fields() {
    let environment: super::SystemEnvironment = serde_json::from_value(serde_json::json!({
        "system_id": "system-1",
        "system_name": "FidesLayer",
        "prompt": "Test the local environment at http://localhost:5173/.",
        "runtime": "docker",
        "site_url": "http://localhost:5173/"
    }))
    .expect("environment prompt contract");

    assert_eq!(
        environment.prompt,
        "Test the local environment at http://localhost:5173/."
    );
    let serialized = serde_json::to_value(environment).expect("environment serialization");
    assert!(serialized.get("runtime").is_none());
    assert!(serialized.get("site_url").is_none());
}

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
