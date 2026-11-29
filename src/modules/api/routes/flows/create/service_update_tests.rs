use super::{flow_for_create_request, CreateFlowRequest};
use crate::modules::api::service::{flows_update_service::flow_for_update_request, UpdateFlowRequest};

const FLOWCHART: &str = "flowchart TD\n    Start --> Complete";

#[test]
fn flow_for_update_request_replaces_the_normalized_flowchart() {
    let existing = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: Some("Original flow".to_string()),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: Some(FLOWCHART.to_string().into()),
            report_ids: Vec::new(),
            tags: crate::modules::api::tags::Tags::default(),
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid existing flow");
    let updated = flow_for_update_request(
        existing,
        &UpdateFlowRequest {
            name: Some("Checkout purchase".to_string()),
            instructions: Some("Verify a customer can complete a purchase".to_string()),
            mermaid_flowchart: Some("flowchart LR\nStart --> Complete".to_string().into()),
            report_ids: None,
            tags: None,
        },
    )
    .expect("valid update request");
    assert_eq!(updated.id, "flow-1");
    assert_eq!(updated.system_id.as_deref(), Some("system-1"));
    assert_eq!(updated.created_at, "2026-08-12T00:00:00Z");
    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(
        updated.instructions,
        "Verify a customer can complete a purchase"
    );
    assert_eq!(
        updated.mermaid_flowchart,
        "flowchart LR\nStart --> Complete"
    );
}
