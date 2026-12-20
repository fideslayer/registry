use super::{
    ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, Value,
};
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

/// Projects one expected artifact into its report-summary entry.
pub(crate) fn artifact_summary_item(
    artifacts: &[Value],
    failure: Option<&Value>,
    kind: &str,
    label: &str,
    requirement: ArtifactRequirementLevel,
    fallback_reason: &str,
    applicable: bool,
) -> EvidenceArtifactSummary {
    let artifact = artifacts
        .iter()
        .find(|artifact| artifact.get("kind").and_then(Value::as_str) == Some(kind));
    let url = artifact
        .and_then(|artifact| artifact.get("url"))
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let status = if artifact.is_some() {
        EvidenceArtifactStatus::Ready
    } else if applicable {
        EvidenceArtifactStatus::Missing
    } else {
        EvidenceArtifactStatus::NotApplicable
    };
    let reason = match status {
        EvidenceArtifactStatus::Missing => {
            Some(missing_artifact_reason(failure, kind, fallback_reason))
        }
        EvidenceArtifactStatus::NotApplicable => Some("This flow has no browser steps.".to_string()),
        _ => None,
    };
    EvidenceArtifactSummary {
        kind: kind.to_string(),
        label: label.to_string(),
        status,
        requirement,
        url,
        reason,
    }
}

/// Selects a missing-artifact explanation, retaining the browser-trace diagnostic.
fn missing_artifact_reason(failure: Option<&Value>, kind: &str, fallback_reason: &str) -> String {
    if kind == "playwright-trace" {
        return failure
            .and_then(|value| value.get("browser_trace_reason"))
            .and_then(Value::as_str)
            .unwrap_or(fallback_reason)
            .to_string();
    }
    fallback_reason.to_string()
}
