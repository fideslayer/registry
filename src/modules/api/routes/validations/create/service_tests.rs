use crate::modules::api::service::EnvironmentRef;

use super::*;

#[test]
fn create_request_normalizes_validation_inputs() {
    let validation = validation_for_create_request(CreateValidationRequest {
        change_context: serde_json::json!({ "summary": "Checkout report" }),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: vec![" flow-1 ".to_string(), String::new()],
        run_ids: vec![" run-1 ".to_string(), " ".to_string()],
    })
    .expect("valid validation request");

    assert_eq!(validation.environment.key().as_str(), "staging");
    assert_eq!(validation.flow_ids, vec!["flow-1"]);
    assert_eq!(validation.run_ids, vec!["run-1"]);
}

#[test]
fn create_request_requires_a_flow() {
    let error = validation_for_create_request(CreateValidationRequest {
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: Vec::new(),
        run_ids: Vec::new(),
    })
    .expect_err("empty flow ids are rejected");

    assert!(error.to_string().contains("at least one flow"));
}
