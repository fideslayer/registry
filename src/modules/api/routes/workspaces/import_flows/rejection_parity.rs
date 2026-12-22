//! Proves the create, update, and import Flow content paths reject an invalid Mermaid
//! flowchart identically, since all three share the same content layer.
use super::{imported_flow, ApiError, Flow, WorkspaceExportFlow};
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
fn invalid_mermaid_flowchart_rejected_identically_across_create_update_and_import_paths() {
    let invalid_mermaid = "not a flowchart";

    let create_result = flow_for_create_request(
        CreateFlowRequest {
            system_id: Some("system-1".to_string()),
            name: Some("Checkout purchase".to_string()),
            instructions: "Verify checkout".to_string(),
            mermaid_flowchart: Some(invalid_mermaid.to_string().into()),
            report_ids: Vec::new(),
            tags: Tags::default(),
        },
        "system-1".to_string(),
        "flow-1".to_string(),
        "2026-08-12T00:00:00Z".to_string(),
    );
    assert!(matches!(create_result, Err(ApiError::BadRequest(_))));

    let update_result = flow_for_update_request(
        other_flow_for_update(),
        &UpdateFlowRequest {
            name: None,
            instructions: None,
            mermaid_flowchart: Some(invalid_mermaid.to_string().into()),
            report_ids: None,
            tags: None,
        },
    );
    assert!(matches!(update_result, Err(ApiError::BadRequest(_))));

    let mut export = export_flow("Checkout purchase", Tags::default());
    export.mermaid_flowchart = Some(invalid_mermaid.to_string());
    let import_result = imported_flow(&export, "system-1", &[]);
    assert!(matches!(import_result, Err(ApiError::BadRequest(_))));
}
