use super::{flow_for_create_request, CreateFlowRequest};
use crate::modules::api::service::{
    flows_update_service::flow_for_update_request, UpdateFlowRequest,
};

const FLOWCHART: &str = "flowchart TD\n    Start --> Complete";

#[test]
fn flow_for_create_request_uses_a_goal_based_name_for_blank_names() {
    let request = CreateFlowRequest {
        system_id: Some(" system-1 ".to_string()),
        name: Some("  ".to_string()),
        instructions: "Verify a customer can complete checkout".to_string(),
        mermaid_flowchart: Some(FLOWCHART.to_string().into()),
        report_ids: Vec::new(),
        tags: Vec::new(),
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
    assert_eq!(flow.mermaid_flowchart, FLOWCHART);
}

#[test]
fn flow_for_create_request_normalizes_a_valid_flowchart() {
    let request = CreateFlowRequest {
        system_id: Some("system-1".to_string()),
        name: None,
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: Some(
            "\r\nflowchart LR\r\nStart --> Complete\r\n"
                .to_string()
                .into(),
        ),
        report_ids: Vec::new(),
        tags: Vec::new(),
    };
    let flow = flow_for_create_request(
        request,
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid Flow with no report configuration");
    assert_eq!(flow.instructions, "Verify checkout");
    assert_eq!(flow.mermaid_flowchart, "flowchart LR\nStart --> Complete");
}

#[test]
fn flow_for_update_request_replaces_the_normalized_flowchart() {
    let existing = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: Some("Original flow".to_string()),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: Some(FLOWCHART.to_string().into()),
            report_ids: Vec::new(),
            tags: Vec::new(),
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

#[test]
fn flow_for_create_request_trims_deduplicates_and_drops_blank_flow_tags() {
    let flow = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: None,
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: None,
            report_ids: Vec::new(),
            tags: vec![
                " smoke ".to_string(),
                "   ".to_string(),
                "SMOKE".to_string(),
                "checkout".to_string(),
            ],
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid tags");

    assert_eq!(flow.tags, ["smoke", "checkout"]);
}
