use super::super::{flow_for_update_request, Flow};

#[test]
fn flow_for_update_request_changes_only_supplied_fields() {
    let request = serde_json::from_value(
        serde_json::json!({ "name": "Checkout purchase", "tags": ["smoke", "SMOKE"] }),
    )
        .expect("partial update request");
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
        &request,
    )
    .expect("valid partial update request");

    assert_eq!(updated.name, "Checkout purchase");
    assert_eq!(updated.tags.as_ref(), ["smoke"]);
    assert_eq!(updated.instructions, "Verify checkout");
}
#[test]
fn flow_for_update_request_clears_tags_when_an_empty_array_is_supplied() {
    let request = serde_json::from_value(serde_json::json!({ "tags": [] }))
        .expect("empty tag replacement request");
    let existing = Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Original flow".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::try_from(vec!["smoke".to_string()])
            .expect("existing tags"),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    };

    let updated = flow_for_update_request(existing, &request).expect("valid tag clear");

    assert!(updated.tags.is_empty());
}

#[test]
fn flow_for_update_request_replaces_the_normalized_flowchart() {
    let request = serde_json::from_value(
        serde_json::json!({ "mermaid_flowchart": "\r\nflowchart LR\r\nStart --> Complete\r\n" }),
    )
    .expect("mermaid update request");
    let updated = flow_for_update_request(
        Flow {
            id: "flow-1".to_string(),
            system_id: Some("system-1".to_string()),
            name: "Original flow".to_string(),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: "flowchart TD\n    Start --> Complete".to_string(),
            report_ids: Vec::new(),
            tags: crate::modules::api::tags::Tags::default(),
            created_at: "2026-08-12T00:00:00Z".to_string(),
        },
        &request,
    )
    .expect("valid mermaid update request");

    assert_eq!(updated.mermaid_flowchart, "flowchart LR\nStart --> Complete");
    assert_eq!(updated.instructions, "Verify checkout");
}
