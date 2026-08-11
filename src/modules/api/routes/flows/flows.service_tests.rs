use std::collections::BTreeMap;

use serde_json::json;

use super::{flow_for_create_request, ApiError, CreateFlowRequest};

#[test]
fn flow_for_create_request_uses_a_goal_based_name_for_blank_names() {
    let request = CreateFlowRequest {
        system_id: Some(" system-1 ".to_string()),
        name: Some("  ".to_string()),
        site_url: "https://preview.example".to_string(),
        environments: BTreeMap::default(),
        goal: "Verify a customer can complete checkout".to_string(),
        auth_hint: Some("  sign in first  ".to_string()),
        success_hint: Some("  receipt is visible  ".to_string()),
        report_template: Some(json!({"summary": "required"})),
        agent_count: Some(2),
        agent_roles: Some(vec!["browser".to_string()]),
    };

    let flow = flow_for_create_request(
        request,
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid flow request");

    assert_eq!(flow.id, "flow-1");
    assert_eq!(flow.system_id.as_deref(), Some("system-1"));
    assert_eq!(flow.name, "Verify a customer can complete checkout");
    assert_eq!(flow.auth_hint.as_deref(), Some("sign in first"));
    assert_eq!(flow.success_hint.as_deref(), Some("receipt is visible"));
}

#[test]
fn flow_for_create_request_rejects_non_object_report_templates() {
    let request = CreateFlowRequest {
        system_id: Some("system-1".to_string()),
        name: None,
        site_url: String::new(),
        environments: BTreeMap::default(),
        goal: "Verify checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: Some(json!(["not", "an", "object"])),
        agent_count: None,
        agent_roles: None,
    };

    let error = flow_for_create_request(
        request,
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect_err("array report templates are invalid");

    assert!(matches!(
        error,
        ApiError::BadRequest(message) if message == "report_template must be a JSON object"
    ));
}
