use std::collections::HashSet;

use super::super::ApiError;

#[cfg(test)]
#[path = "validate_shorthand_references_tests.rs"]
mod tests;

/// Validates shorthand `/flow-name` composition references.
pub(super) fn validate(instructions: &str, names: &HashSet<&str>) -> Result<(), ApiError> {
    for word in instructions.split_whitespace().filter(|word| {
        word.starts_with('/') && !word.starts_with("/flow:") && !word.starts_with("/report:")
    }) {
        let reference = word.trim_matches(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '/' | '-' | '_' | '.')
        });
        // DSR requests a starting State; it is not a reusable Flow selection.
        if reference == "/dsr" {
            continue;
        }
        let Some(reference_name) = reference.strip_prefix('/') else {
            return Err(invalid_reference());
        };
        if reference_name.is_empty()
            || !reference_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            || !names.contains(reference_name)
        {
            return Err(invalid_reference());
        }
    }
    Ok(())
}

/// Creates the consistent validation error for an invalid shorthand reference.
fn invalid_reference() -> ApiError {
    ApiError::BadRequest("slash references must name selected catalog flows".to_string())
}
