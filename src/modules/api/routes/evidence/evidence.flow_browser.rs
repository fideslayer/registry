use crate::modules::api::service::{EvidenceKind, EvidenceRequirement};

/// Words in Flow instructions that show a browser or page is driven.
const BROWSER_WORDS: [&str; 12] = [
    "browser",
    "playwright",
    "screenshot",
    "screenshots",
    "click",
    "navigate",
    "page",
    "button",
    "form",
    "login",
    "ui",
    "tab",
];

#[cfg(test)]
#[path = "evidence.flow_browser_tests.rs"]
mod tests;

/// Decides whether a Flow uses a browser, from its evidence requirements and instructions.
pub(crate) fn flow_uses_browser(instructions: &str, requirements: &[EvidenceRequirement]) -> bool {
    requirements
        .iter()
        .any(|requirement| matches!(requirement.kind, EvidenceKind::Screenshot))
        || instructions
            .to_lowercase()
            .split(|character: char| !character.is_alphanumeric())
            .any(|word| BROWSER_WORDS.contains(&word))
        || instructions.split_whitespace().any(is_flow_call)
}

/// Checks whether a word calls another Flow by its `/flow-name` form.
fn is_flow_call(word: &str) -> bool {
    word.strip_prefix('/').is_some_and(|name| {
        !name.is_empty()
            && name
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
    })
}
