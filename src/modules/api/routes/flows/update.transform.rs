use super::{ApiError, Flow, UpdateFlowRequest};
use crate::modules::api::service::{
    flows_create_service::normalized_flow_tags,
    flows_route_service::flowchart::validate_mermaid_flowchart,
};

/// Applies fields supplied by an authorized Flow update request.
pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    if let Some(name) = request.name.as_deref() {
        flow.name = name.to_string();
    }
    if let Some(instructions) = request.instructions.as_deref() {
        flow.instructions = instructions.to_string();
    }
    if let Some(mermaid_flowchart) = request.mermaid_flowchart.as_deref() {
        flow.mermaid_flowchart = validate_mermaid_flowchart(mermaid_flowchart)?;
    }
    if let Some(report_ids) = &request.report_ids {
        flow.report_ids.clone_from(report_ids);
    }
    if let Some(tags) = &request.tags {
        flow.tags = normalized_flow_tags(tags.clone())?;
    }
    Ok(flow)
}