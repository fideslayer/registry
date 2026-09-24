use super::super::{flow_for_update_request, ApiError, Flow, UpdateFlowRequest};

fn original_flow() -> Flow {
    Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Original flow".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

#[test]
fn flow_for_update_request_preserves_identity_and_system() {
    let updated = flow_for_update_request(
        Flow {
            id: "flow-1".to_string(),
            system_id: Some("system-1".to_string()),
            name: "Original flow".to_string(),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: String::new(),
            report_ids: Vec::new(),
            tags: crate::modules::api::tags::Tags::default(),
            created_at: "2026-08-12T00:00:00Z".to_string(),
        },
        &UpdateFlowRequest {
            name: Some("Checkout purchase".to_string()),
            instructions: Some("Verify a customer can complete a purchase".to_string()),
            mermaid_flowchart: None,
            report_ids: None,
            tags: None,
        },
    )
    .expect("valid update request");

    assert_eq!(updated.id, "flow-1");
    assert_eq!(updated.system_id.as_deref(), Some("system-1"));
    assert_eq!(updated.created_at, "2026-08-12T00:00:00Z");
    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.instructions, "Verify a customer can complete a purchase");
}

#[test]
fn flow_for_update_request_trims_a_supplied_name() {
    let updated = flow_for_update_request(
        original_flow(),
        &UpdateFlowRequest {
            name: Some("  Checkout purchase  ".to_string()),
            instructions: None,
            mermaid_flowchart: None,
            report_ids: None,
            tags: None,
        },
    )
    .expect("valid update request");

    assert_eq!(updated.name, "Checkout purchase");
}

#[test]
fn flow_for_update_request_rejects_a_blank_name() {
    let result = flow_for_update_request(
        original_flow(),
        &UpdateFlowRequest {
            name: Some("   ".to_string()),
            instructions: Some("Verify a customer can complete a purchase".to_string()),
            mermaid_flowchart: None,
            report_ids: None,
            tags: None,
        },
    );

    assert!(matches!(result, Err(ApiError::BadRequest(_))));
}