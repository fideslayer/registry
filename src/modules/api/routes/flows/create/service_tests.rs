use super::{flow_for_create_request, CreateFlowRequest};

const FLOWCHART: &str = "flowchart TD\n    Start --> Complete";

#[test]
fn flow_for_create_request_uses_a_goal_based_name_for_blank_names() {
    let request = CreateFlowRequest {
        system_id: Some(" system-1 ".to_string()),
        name: Some("  ".to_string()),
        instructions: "Verify a customer can complete checkout".to_string(),
        mermaid_flowchart: Some(FLOWCHART.to_string().into()),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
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
        tags: crate::modules::api::tags::Tags::default(),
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

#[path = "service_tags_tests.rs"]
mod tags_tests;
