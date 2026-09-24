//! Shared content constructor/application layer for the create, update, and import Flow
//! paths. Identity/report fields are caller-specific and untouched here; only explicit
//! content fields (`name`, `instructions`, `mermaid_flowchart`, `tags`) are handled. Tags
//! arrive pre-validated by the `Tags` collection at each deserialization boundary.

use super::{
    flowchart::validate_mermaid_flowchart, normalized_flow_name, require_flow_instructions,
};
use crate::modules::api::service::{ApiError, Flow};

#[cfg(test)]
#[path = "flows.content_tests.rs"]
mod tests;

#[path = "flows.content_types.rs"]
mod types;
pub(crate) use types::{FlowContentInput, FlowIdentity, RequiredFlowContent};

/// Validates every supplied field, then applies it onto an existing Flow shell; a rejected
/// field never leaves the Flow partially updated, and omitted fields stay untouched.
pub(crate) fn apply_flow_content(flow: &mut Flow, input: FlowContentInput) -> Result<(), ApiError> {
    let name = input.name.map(|name| normalized_flow_name(&name)).transpose()?;
    if let Some(instructions) = &input.instructions {
        require_flow_instructions(instructions)?;
    }
    let mermaid_flowchart = input
        .mermaid_flowchart
        .map(|raw| validate_mermaid_flowchart(&raw))
        .transpose()?;

    if let Some(name) = name {
        flow.name = name;
    }
    if let Some(instructions) = input.instructions {
        flow.instructions = instructions;
    }
    if let Some(mermaid_flowchart) = mermaid_flowchart {
        flow.mermaid_flowchart = mermaid_flowchart;
    }
    if let Some(tags) = input.tags {
        flow.tags = tags;
    }
    Ok(())
}

/// Validates required content, then constructs a brand-new Flow; create and import paths
/// never initialize a blank Flow shell before validation can reject it.
pub(crate) fn new_flow(
    identity: FlowIdentity,
    content: RequiredFlowContent,
) -> Result<Flow, ApiError> {
    let name = normalized_flow_name(&content.name)?;
    require_flow_instructions(&content.instructions)?;
    let mermaid_flowchart = match content.mermaid_flowchart {
        Some(raw) => validate_mermaid_flowchart(&raw)?,
        None => String::new(),
    };
    Ok(Flow {
        id: identity.id,
        system_id: Some(identity.system_id),
        name,
        instructions: content.instructions,
        mermaid_flowchart,
        report_ids: identity.report_ids,
        tags: content.tags,
        created_at: identity.created_at,
    })
}
