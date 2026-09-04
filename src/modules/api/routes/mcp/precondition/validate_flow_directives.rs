use std::collections::HashSet;

use super::super::ApiError;

/// Validates exact Flow names provided through `/flow:<flow name>` directives.
pub(super) fn validate(instructions: &str, names: &HashSet<&str>) -> Result<(), ApiError> {
    for line in instructions.lines() {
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
