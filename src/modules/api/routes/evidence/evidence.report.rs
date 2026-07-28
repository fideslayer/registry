use super::{EvidenceArtifactStatus, EvidenceArtifactSummary, Value};

/// Extract artifacts operation for the product API server.
pub(crate) fn extract_artifacts(
    current: Option<&Value>,
    last_result: Option<&Value>,
) -> Vec<Value> {
    current
        .and_then(|value| value.get("artifacts"))
        .or_else(|| last_result.and_then(|value| value.get("container")?.get("artifacts")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Artifact summary operation for the product API server.
pub(crate) fn artifact_summary(
    artifacts: &[Value],
    failure: Option<&Value>,
) -> Vec<EvidenceArtifactSummary> {
    [
        (
            "trace",
            "Runtime trace",
            "The bridge did not persist the full runtime trace.",
        ),
        (
            "log",
            "Agent log",
            "The manager did not persist the agent log tail.",
        ),
        (
            "playwright-trace",
            "Playwright trace",
            "No Playwright trace was captured for this run.",
        ),
        (
            "screenshot",
            "Screenshots",
            "No standalone screenshots were captured for this run.",
        ),
    ]
    .into_iter()
    .map(|(kind, label, fallback_reason)| {
        artifact_summary_item(artifacts, failure, kind, label, fallback_reason)
    })
    .collect()
}

/// Artifact summary item operation for the product API server.
pub(crate) fn artifact_summary_item(
    artifacts: &[Value],
    failure: Option<&Value>,
    kind: &str,
    label: &str,
    fallback_reason: &str,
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
    } else {
        EvidenceArtifactStatus::Missing
    };
    let reason = (status == EvidenceArtifactStatus::Missing)
        .then(|| missing_artifact_reason(failure, kind, fallback_reason));
    EvidenceArtifactSummary {
        kind: kind.to_string(),
        label: label.to_string(),
        status,
        url,
        reason,
    }
}

/// Missing artifact reason operation for the product API server.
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
