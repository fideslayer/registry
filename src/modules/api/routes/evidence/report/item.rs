use super::{
    ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, Value,
};
use crate::modules::api::service::{EvidenceKind, EvidenceRequirement};

/// Words in Flow instructions that show a browser or page is driven.
const BROWSER_WORDS: [&str; 31] = [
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
    "open",
    "visit",
    "go",
    "sign",
    "submit",
    "fill",
    "type",
    "select",
    "press",
    "hover",
    "scroll",
    "link",
    "menu",
    "input",
    "dialog",
    "modal",
    "dashboard",
    "checkbox",
    "upload",
];

/// Words in Flow instructions that show an API-only call. A URL scheme alone is
/// not enough, because pages use URLs too. A bare http or https word counts only with `request`.
const API_WORDS: [&str; 3] = ["curl", "endpoint", "endpoints"];

/// Decides whether a Flow uses a browser. It fails closed: a Flow uses a browser
/// unless its instructions show an API call and no browser action or Flow call.
pub(crate) fn flow_uses_browser(instructions: &str, requirements: &[EvidenceRequirement]) -> bool {
    if requirements
        .iter()
        .any(|requirement| matches!(requirement.kind, EvidenceKind::Screenshot))
    {
        return true;
    }
    let lowercase = instructions.to_lowercase();
    let words: Vec<&str> = lowercase
        .split(|character: char| !character.is_alphanumeric())
        .collect();
    // A bare `http` or `https` counts as an API word only with `request`; a URL such as `http://host/page` does not.
    let has_request_word = words.contains(&"request");
    let has_api_word = words.iter().any(|word| API_WORDS.contains(word))
        || (has_request_word
            && lowercase.split_whitespace().any(|token| {
                matches!(
                    token.trim_matches(|character: char| !character.is_alphanumeric()),
                    "http" | "https"
                )
            }));
    let has_browser_word = words.iter().any(|word| BROWSER_WORDS.contains(word));
    let has_flow_call = instructions.split_whitespace().any(is_flow_call);
    !(has_api_word && !has_browser_word && !has_flow_call)
}

/// Checks whether a word calls another Flow by its `/flow-name` form.
fn is_flow_call(word: &str) -> bool {
    let word = word
        .trim_matches(|character: char| matches!(character, '"' | '\'' | '`' | '(' | ')'))
        .trim_end_matches(['.', ',', ';', ':', '!', '?'])
        .trim_matches(|character: char| matches!(character, '"' | '\'' | '`' | '(' | ')'));
    word.strip_prefix('/').is_some_and(|name| {
        !name.is_empty()
            && name.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
            })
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
