use super::{flow_for_create_request, CreateFlowRequest};
use crate::modules::api::service::{
    flows_update_service::flow_for_update_request, UpdateFlowRequest,
};

#[test]
fn flow_for_create_request_uses_a_goal_based_name_for_blank_names() {
    let request = CreateFlowRequest {
        system_id: Some(" system-1 ".to_string()),
        name: Some("  ".to_string()),
        skill: "Verify a customer can complete checkout".to_string(),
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
}

#[test]
fn flow_for_create_request_preserves_a_skill_without_report_configuration() {
    let request = CreateFlowRequest {
        system_id: Some("system-1".to_string()),
        name: None,
        skill: "Verify checkout".to_string(),
    };

    let flow = flow_for_create_request(
        request,
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid Flow with no report configuration");

    assert_eq!(flow.skill, "Verify checkout");
}

#[test]
fn flow_for_update_request_preserves_identity_and_system() {
    let existing = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: Some("Original flow".to_string()),
            skill: "Verify checkout".to_string(),
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid existing flow");

    let updated = flow_for_update_request(
        existing,
        &UpdateFlowRequest {
            name: "Checkout purchase".to_string(),
            skill: "Verify a customer can complete a purchase".to_string(),
        },
    )
    .expect("valid update request");

    assert_eq!(updated.id, "flow-1");
    assert_eq!(updated.system_id.as_deref(), Some("system-1"));
    assert_eq!(updated.created_at, "2026-08-12T00:00:00Z");
    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.skill, "Verify a customer can complete a purchase");
}
