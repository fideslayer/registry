use super::super::{flow_for_create_request, CreateFlowRequest};

#[test]
fn flow_for_create_request_trims_deduplicates_and_drops_blank_flow_tags() {
    let flow = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: None,
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: None,
            report_ids: Vec::new(),
            tags: crate::modules::api::tags::Tags::try_from(vec![
                " smoke ".to_string(),
                "   ".to_string(),
                "SMOKE".to_string(),
                "checkout".to_string(),
            ])
            .expect("valid tags"),
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid tags");

    assert_eq!(flow.tags.as_ref(), ["smoke", "checkout"]);
}
