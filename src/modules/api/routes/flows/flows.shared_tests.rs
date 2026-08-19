use crate::modules::api::service::DeploymentEnvironment;

#[test]
fn flow_shared_types_have_nonzero_layouts() {
    assert!(std::mem::size_of::<super::Flow>() > 0);
    assert!(std::mem::size_of::<super::CreateFlowRequest>() > 0);
}

#[test]
fn update_flow_request_rejects_whitespace_only_required_strings_at_json_ingress() {
    for (request, expected_error) in [
        (
            serde_json::json!({ "name": "   ", "skill": "Verify checkout" }),
            "name must not be blank",
        ),
        (
            serde_json::json!({ "name": "Checkout", "skill": "   " }),
            "skill must not be blank",
        ),
    ] {
        let error = serde_json::from_value::<super::UpdateFlowRequest>(request)
            .expect_err("blank update fields must be rejected before the service layer");

        assert!(error.to_string().contains(expected_error));
    }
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
    let environment: DeploymentEnvironment = serde_json::from_value(serde_json::json!({
        "reference": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "local"
        },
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
