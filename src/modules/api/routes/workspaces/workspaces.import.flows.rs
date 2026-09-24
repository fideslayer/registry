use super::super::super::export::WorkspaceExportFlow;
use crate::modules::api::service::{
    flows_create_service::normalized_flow_tags,
    flows_route_service::flowchart::validate_mermaid_flowchart, now_iso, ApiError, Flow,
};

/// Materializes portable Flow content while preserving an unambiguous destination identity.
pub(super) fn imported_flow(
    flow: &WorkspaceExportFlow,
    system_id: &str,
    existing: &[Flow],
) -> Result<Flow, ApiError> {
    if flow.name.trim().is_empty() {
        return Err(ApiError::BadRequest("flow name is required".to_string()));
    }
    if flow.instructions.trim().is_empty() {
        return Err(ApiError::BadRequest("flow instructions is required".to_string()));
    }
    let matches = existing.iter().filter(|current| {
        current.system_id.as_deref() == Some(system_id) && current.name.trim() == flow.name.trim()
    }).collect::<Vec<_>>();
    let current = match matches.as_slice() { [current] => Some(*current), _ => None };
    Ok(Flow {
        id: current.map_or_else(|| uuid::Uuid::new_v4().to_string(), |value| value.id.clone()),
        system_id: Some(system_id.to_string()),
        name: flow.name.trim().to_string(),
        instructions: flow.instructions.clone(),
        mermaid_flowchart: flow
            .mermaid_flowchart
            .as_deref()
            .map(validate_mermaid_flowchart)
            .transpose()?
            .unwrap_or_default(),
        report_ids: current.map_or_else(Vec::new, |value| value.report_ids.clone()),
        tags: normalized_flow_tags(flow.tags.clone())?,
        created_at: current.map_or_else(now_iso, |value| value.created_at.clone()),
    })
}
