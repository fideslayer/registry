use super::{ApiError, Flow, UpdateFlowRequest};
use crate::modules::api::service::flows_route_service::content::{
    apply_flow_content, FlowContentInput,
};

/// Applies fields supplied by an authorized Flow update request, leaving omitted fields unchanged.
pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    apply_flow_content(
        &mut flow,
        FlowContentInput {
            name: request.name.clone(),
            instructions: request.instructions.clone(),
            mermaid_flowchart: request.mermaid_flowchart.as_deref().map(str::to_string),
            tags: request.tags.clone(),
        },
    )?;
    if let Some(report_ids) = &request.report_ids {
        flow.report_ids.clone_from(report_ids);
    }
    Ok(flow)
}
