use super::{
    ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, Value,
};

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
