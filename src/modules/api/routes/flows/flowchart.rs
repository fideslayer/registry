//! Deterministic safety and shape validation for optional Flow Mermaid source.
//!
//! `mermaid_flowchart` is Registry-owned, optional Flow metadata. Product users do
//! not author it in the web UI; authorized MCP clients may supply it through the
//! existing Flow API. A future FidesLayer agent will generate or update this
//! source through the same API, validation, and System authorization boundary.
//! The web UI remains a consumer of product-owned data rather than an authoring
//! surface.

use crate::modules::api::service::ApiError;

/// Maximum accepted Mermaid source size in bytes.
pub(crate) const MAX_FLOWCHART_BYTES: usize = 20 * 1024;
const INVALID_FLOWCHART: &str = "invalid Mermaid flowchart";

/// Validates the narrow Mermaid flowchart contract and returns canonical source.
pub(crate) fn validate_mermaid_flowchart(source: &str) -> Result<String, ApiError> {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let normalized = normalized.trim().to_string();
    if normalized.is_empty()
        || normalized.len() > MAX_FLOWCHART_BYTES
        || normalized.chars().any(is_malformed_control_character)
        || !has_flowchart_declaration(&normalized)
        || contains_prohibited_token(&normalized)
    {
        return Err(ApiError::BadRequest(INVALID_FLOWCHART.to_string()));
    }
    Ok(normalized)
}

const fn is_malformed_control_character(character: char) -> bool {
    character.is_control() && character != '\n' && character != '\t'
}

fn has_flowchart_declaration(source: &str) -> bool {
    let Some(declaration) = source.lines().find(|line| !line.trim().is_empty()) else {
        return false;
    };
    matches!(
        declaration.split_whitespace().next(),
        Some("flowchart" | "graph")
    )
}

fn contains_prohibited_token(source: &str) -> bool {
    let lowercase = source.to_ascii_lowercase();
    lowercase.contains("%%{")
        || lowercase.contains("http://")
        || lowercase.contains("https://")
        || lowercase.contains('<')
        || lowercase.contains("&lt;")
        || lowercase.contains("&gt;")
        || lowercase.contains("&#")
        || ["click", "href", "link"]
            .into_iter()
            .any(|token| contains_word(&lowercase, token))
}

fn contains_word(source: &str, word: &str) -> bool {
    source.match_indices(word).any(|(index, _)| {
        let before = source
            .get(..index)
            .and_then(|prefix| prefix.chars().next_back());
        let after = source
            .get(index + word.len()..)
            .and_then(|suffix| suffix.chars().next());
        [before, after]
            .into_iter()
            .flatten()
            .all(|character| !character.is_ascii_alphanumeric() && character != '_')
    })
}

#[cfg(test)]
#[path = "flowchart_tests.rs"]
mod tests;
