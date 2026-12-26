//! Mermaid parser integration for optional Flow source.
//!
//! `mermaid_flowchart` is Registry-owned, optional Flow metadata. Product users do
//! not author it in the web UI; authorized MCP clients may supply it through the
//! existing Flow API. A future `FidesLayer` agent will generate or update this
//! source through the same API and System authorization boundary.
//!
//! Registry delegates Mermaid grammar validation to `merman-core`, the pinned
//! headless Rust Mermaid parser. The web renderer remains responsible for strict
//! rendering configuration; Registry does not maintain a competing Mermaid grammar.

use merman_core::SemanticParser;

use crate::modules::api::service::ApiError;

/// Maximum accepted Mermaid source size in bytes.
pub(crate) const MAX_FLOWCHART_BYTES: usize = 20 * 1024;
/// Stable client-facing message for malformed or unsupported Mermaid source.
const INVALID_FLOWCHART: &str = "invalid Mermaid flowchart";
/// Mermaid parser diagram type accepted for persisted Flowchart source.
const FLOWCHART_DIAGRAM_TYPE: &str = "flowchart-v2";

/// Parses and canonicalizes one optional Flowchart source with the pinned Mermaid parser.
pub(crate) fn validate_mermaid_flowchart(source: &str) -> Result<String, ApiError> {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let normalized = normalized.trim().to_string();
    if normalized.is_empty() || normalized.len() > MAX_FLOWCHART_BYTES {
        return Err(invalid_flowchart());
    }

    let diagram = SemanticParser::new()
        .parse_diagram_sync(&normalized)
        .map_err(|_parse_error| invalid_flowchart())?;
    if diagram.metadata.diagram_type != FLOWCHART_DIAGRAM_TYPE {
        return Err(invalid_flowchart());
    }

    Ok(normalized)
}

/// Builds the uniform bad-request response used for Flowchart validation failures.
fn invalid_flowchart() -> ApiError {
    ApiError::BadRequest(INVALID_FLOWCHART.to_string())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
