use super::*;

fn environment() -> EnvironmentRef {
    EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
        .expect("environment reference")
}

#[test]
fn validation_start_response_uses_canonical_validation_field() {
    let validation = Validation {
        id: "validation-1".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout sanity" }),
        environment: environment(),
        flow_ids: vec!["flow-checkout".to_string()],
        run_ids: vec!["run-checkout".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };
    let response = StartValidationRunsResponse {
        validation: validation.clone(),
        release_check: validation,
        runs: Vec::new(),
        flows: Vec::new(),
    };

    let body = serde_json::to_value(response).unwrap();

    assert_eq!(body["validation"]["id"], "validation-1");
    assert_eq!(body["validation"]["id"], "validation-1");
}

#[test]
fn validation_start_request_carries_manual_validation_intent() {
    let request: StartValidationRunsRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "kind": "manual", "summary": "Checkout sanity" },
        "environment": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        },
        "flow_ids": ["flow-checkout", "flow-login"]
    }))
    .unwrap();

    assert_eq!(request.environment, environment());
    assert_eq!(request.flow_ids, vec!["flow-checkout", "flow-login"]);
    assert_eq!(request.change_context["summary"], "Checkout sanity");
}
