use super::{imported_flow, ApiError, Flow, WorkspaceExportFlow};
use crate::modules::api::tags::Tags;

fn export_flow(name: &str, tags: Tags) -> WorkspaceExportFlow {
    WorkspaceExportFlow {
        name: name.to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: Some("flowchart TD\n    Start --> Complete".to_string()),
        tags,
    }
}

#[test]
fn imported_flow_allocates_a_new_identity_when_no_existing_flow_matches() {
    let flow = imported_flow(&export_flow("Checkout purchase", Tags::default()), "system-1", &[])
        .expect("valid import");
    assert_eq!(flow.system_id.as_deref(), Some("system-1"));
    assert_eq!(flow.name, "Checkout purchase");
    assert!(!flow.id.is_empty());
}

#[test]
fn imported_flow_preserves_identity_and_relationships_of_the_unique_matching_flow() {
    let existing = Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout purchase".to_string(),
        instructions: "Old instructions".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: vec!["report-1".to_string()],
        tags: Tags::default(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    };
    let flow = imported_flow(
        &export_flow("Checkout purchase", Tags::default()),
        "system-1",
        &[existing],
    )
    .expect("valid import");
    assert_eq!(flow.id, "flow-1");
    assert_eq!(flow.report_ids, ["report-1".to_string()]);
    assert_eq!(flow.created_at, "2026-08-12T00:00:00Z");
    assert_eq!(flow.instructions, "Verify checkout");
}

#[test]
fn imported_flow_carries_the_validated_tags() {
    let tags = Tags::try_from(vec![
        " smoke ".to_string(),
        "   ".to_string(),
        "SMOKE".to_string(),
        "checkout".to_string(),
    ])
    .expect("valid tags");
    let flow = imported_flow(&export_flow("Checkout purchase", tags), "system-1", &[])
        .expect("valid import");
    assert_eq!(flow.tags.as_ref(), ["smoke", "checkout"]);
}

#[test]
fn imported_flow_rejects_a_blank_name() {
    let result = imported_flow(&export_flow("   ", Tags::default()), "system-1", &[]);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
}

#[test]
fn imported_flow_rejects_blank_instructions() {
    let mut export = export_flow("Checkout purchase", Tags::default());
    export.instructions = "   ".to_string();
    let result = imported_flow(&export, "system-1", &[]);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
}
