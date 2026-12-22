//! Proves the create, update, and import Flow content paths normalize explicitly
//! supplied content identically, since all three share the same content layer.
use super::{imported_flow, Flow, WorkspaceExportFlow};
use crate::modules::api::service::{
    flows_create_service::flow_for_create_request, flows_update_service::flow_for_update_request,
    CreateFlowRequest, UpdateFlowRequest,
};
use crate::modules::api::tags::Tags;

fn other_flow_for_update() -> Flow {
    Flow {
        id: "flow-2".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Original flow".to_string(),
        instructions: "Old instructions".to_string(),
        mermaid_flowchart: String::new(),
        report_ids: Vec::new(),
        tags: Tags::default(),
        created_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

fn export_flow(name: &str, tags: Tags) -> WorkspaceExportFlow {
    WorkspaceExportFlow {
        name: name.to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: Some("flowchart TD\n    Start --> Complete".to_string()),
        tags,
    }
}

#[test]
fn same_tags_and_mermaid_normalize_identically_across_create_update_and_import_paths() {
    let raw_mermaid = "\r\nflowchart LR\r\nStart --> Complete\r\n";
    let raw_tags = Tags::try_from(vec![
        " smoke ".to_string(),
        "SMOKE".to_string(),
        "checkout".to_string(),
    ])
    .expect("valid tags");

    let created = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: Some("Checkout purchase".to_string()),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: Some(raw_mermaid.to_string().into()),
            report_ids: Vec::new(),
            tags: raw_tags.clone(),
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    )
    .expect("valid create");

    let updated = flow_for_update_request(
        other_flow_for_update(),
        &UpdateFlowRequest {
            name: Some("Checkout purchase".to_string()),
            instructions: Some("Verify checkout".to_string()),
            mermaid_flowchart: Some(raw_mermaid.to_string().into()),
            tags: Some(raw_tags.clone()),
            ..Default::default()
        },
    )
    .expect("valid update");

    let mut export = export_flow("Checkout purchase", raw_tags);
    export.mermaid_flowchart = Some(raw_mermaid.to_string());
    let imported = imported_flow(&export, "system-1", &[]).expect("valid import");

    let expected = Tags::try_from(vec!["smoke".to_string(), "checkout".to_string()])
        .expect("expected tags");
    assert_eq!(created.tags, expected);
    assert_eq!(updated.tags.as_ref(), expected.as_ref());
    assert_eq!(imported.tags, expected);
    assert_eq!(created.mermaid_flowchart, "flowchart LR\nStart --> Complete");
    assert_eq!(created.mermaid_flowchart, updated.mermaid_flowchart);
    assert_eq!(updated.mermaid_flowchart, imported.mermaid_flowchart);
}
