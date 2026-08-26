use std::collections::HashSet;

use super::{ApiError, McpFlowSelection};

/// Validates reusable Flow references and explicit Flow/Report directives.
pub(super) fn validate_slash_references(
    skill: &str,
    selected: &[McpFlowSelection],
) -> Result<(), ApiError> {
    let names: HashSet<&str> = selected.iter().map(|flow| flow.name.as_str()).collect();
    validate_explicit_flow_directives(skill, &names)?;
    validate_shorthand_flow_references(skill, &names)
}

/// Validates exact Flow names provided through `/flow:<flow name>` directives.
fn validate_explicit_flow_directives(skill: &str, names: &HashSet<&str>) -> Result<(), ApiError> {
    for line in skill.lines() {
        let directive = line.trim();
        if let Some(flow_name) = directive.strip_prefix("/flow:") {
            if !names.contains(flow_name.trim()) {
                return Err(ApiError::BadRequest(
                    "flow directives must name a selected catalog Flow".to_string(),
                ));
            }
        }
    }
    Ok(())
}

/// Validates shorthand `/flow-name` composition references.
fn validate_shorthand_flow_references(skill: &str, names: &HashSet<&str>) -> Result<(), ApiError> {
    for word in skill.split_whitespace().filter(|word| {
        word.starts_with('/') && !word.starts_with("/flow:") && !word.starts_with("/report:")
    }) {
        let reference = word.trim_matches(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '/' | '-' | '_' | '.')
        });
        let Some(reference_name) = reference.strip_prefix('/') else {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        };
        if reference_name.is_empty()
            || !reference_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            || !names.contains(reference_name)
        {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        }
    }
    Ok(())
}
