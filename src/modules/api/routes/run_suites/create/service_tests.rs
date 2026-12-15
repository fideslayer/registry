use crate::modules::api::service::EnvironmentRef;

use super::*;

#[test]
fn create_request_normalizes_run_suite_inputs() {
    let run_suite = run_suite_for_create_request(CreateRunSuiteRequest {
        change_context: serde_json::json!({ "summary": "Checkout report" }),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: vec![" flow-1 ".to_string(), String::new()],
        run_ids: vec![" run-1 ".to_string(), " ".to_string()],
    })
    .expect("valid run_suite request");

    assert_eq!(run_suite.environment.key().as_str(), "staging");
    assert_eq!(run_suite.flow_ids, vec!["flow-1"]);
    assert_eq!(run_suite.run_ids, vec!["run-1"]);
}

#[test]
fn create_request_requires_a_flow() {
    let error = run_suite_for_create_request(CreateRunSuiteRequest {
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: Vec::new(),
        run_ids: Vec::new(),
    })
    .expect_err("empty flow ids are rejected");

    assert!(error.to_string().contains("at least one flow"));
}

#[test]
fn create_request_requires_a_system_scoped_environment() {
    let error = run_suite_for_create_request(CreateRunSuiteRequest {
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse_scoped(None, "prod").expect("shared reference"),
        flow_ids: vec!["flow-1".to_string()],
        run_ids: Vec::new(),
    })
    .expect_err("shared environments cannot start a run suite");

    assert!(error.to_string().contains("system_id is required"));
}
