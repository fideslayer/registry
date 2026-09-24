use super::{apply_flow_content, FlowContentInput};
use crate::modules::api::service::{ApiError, Flow};
use crate::modules::api::tags::Tags;

fn blank_flow() -> Flow {
    Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: String::new(),
        instructions: String::new(),
        mermaid_flowchart: String::new(),
        report_ids: Vec::new(),
        tags: Tags::default(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

fn tags(raw: &[&str]) -> Tags {
    Tags::try_from(raw.iter().map(ToString::to_string).collect::<Vec<String>>())
        .expect("valid test tags")
}

#[test]
fn apply_flow_content_leaves_omitted_fields_unchanged() {
    let mut flow = blank_flow();
    flow.name = "Original flow".to_string();
    flow.instructions = "Verify checkout".to_string();

    apply_flow_content(
        &mut flow,
        FlowContentInput {
            name: Some("Checkout purchase".to_string()),
            ..FlowContentInput::default()
        },
    )
    .expect("valid content");

    assert_eq!(flow.name, "Checkout purchase");
    assert_eq!(flow.instructions, "Verify checkout");
    assert!(flow.tags.is_empty());
}

#[test]
fn apply_flow_content_rejects_blank_instructions() {
    let mut flow = blank_flow();
    let result = apply_flow_content(
        &mut flow,
        FlowContentInput {
            instructions: Some("   ".to_string()),
            ..FlowContentInput::default()
        },
    );
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
}

#[test]
fn apply_flow_content_normalizes_mermaid_and_carries_validated_tags() {
    let mut flow = blank_flow();
    apply_flow_content(
        &mut flow,
        FlowContentInput {
            mermaid_flowchart: Some("\r\nflowchart LR\r\nStart --> Complete\r\n".to_string()),
            tags: Some(tags(&[" smoke ", "SMOKE"])),
            ..FlowContentInput::default()
        },
    )
    .expect("valid content");

    assert_eq!(flow.mermaid_flowchart, "flowchart LR\nStart --> Complete");
    assert_eq!(flow.tags.as_ref(), ["smoke"]);
}
