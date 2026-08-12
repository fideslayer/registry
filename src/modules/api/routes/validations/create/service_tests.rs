use super::*;

#[test]
fn create_request_normalizes_validation_inputs() {
    let validation = validation_for_create_request(CreateValidationRequest {
        change_context: serde_json::json!({ "summary": "Checkout report" }),
        environment_key: " staging ".to_string(),
        flow_ids: vec![" flow-1 ".to_string(), String::new()],
        run_ids: vec![" run-1 ".to_string(), " ".to_string()],
    })
    .expect("valid validation request");

    assert_eq!(validation.environment_key, "staging");
    assert_eq!(validation.flow_ids, vec!["flow-1"]);
    assert_eq!(validation.run_ids, vec!["run-1"]);
}

#[test]
fn create_request_requires_an_environment_and_flow() {
    let error = validation_for_create_request(CreateValidationRequest {
        change_context: serde_json::json!({}),
        environment_key: " ".to_string(),
        flow_ids: Vec::new(),
        run_ids: Vec::new(),
    })
    .expect_err("blank environment is rejected");

    assert!(error.to_string().contains("system environment"));
}
