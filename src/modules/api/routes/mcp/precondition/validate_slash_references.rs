use super::{ApiError, McpFlowSelection};

#[path = "validate_flow_directives.rs"]
/// Validates explicit Flow directives against the selected catalog.
mod validate_flow_directives;
#[path = "validate_shorthand_references.rs"]
/// Validates shorthand slash references against the selected catalog.
mod validate_shorthand_references;

/// Validates reusable Flow references and explicit Flow directives.
pub(super) fn validate_slash_references(
    instructions: &str,
    selected: &[McpFlowSelection],
) -> Result<(), ApiError> {
    let names = selected.iter().map(|flow| flow.name.as_str()).collect();
    validate_flow_directives::validate(instructions, &names)?;
    validate_shorthand_references::validate(instructions, &names)
}
