use super::super::super::export::WorkspaceExportFlow;
use crate::modules::api::service::{
    flows_route_service::flowchart::validate_mermaid_flowchart, now_iso, ApiError, Flow,
};

/// Materializes one imported Flow with a fresh server-owned identifier.
pub(super) fn imported_flow(
    flow: &WorkspaceExportFlow,
    system_id: &str,
) -> Result<Flow, ApiError> {
    if flow.instructions.trim().is_empty() {
        return Err(ApiError::BadRequest("flow instructions is required".to_string()));
    }
    Ok(Flow {
        id: uuid::Uuid::new_v4().to_string(),
        system_id: Some(system_id.to_string()),
        name: flow.name.trim().to_string(),
        instructions: flow.instructions.trim().to_string(),
        mermaid_flowchart: flow
            .mermaid_flowchart
            .as_deref()
            .map(validate_mermaid_flowchart)
            .transpose()?
            .unwrap_or_default(),
        report_ids: Vec::new(),
        created_at: now_iso(),
    })
}
