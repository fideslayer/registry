use super::{
    artifact_summary_item, ArtifactRequirementLevel, EvidenceArtifactSummary, Value,
};

/// Projects the standard evidence artifacts into their report-summary entries.
pub(crate) fn artifact_summary(
    artifacts: &[Value],
    failure: Option<&Value>,
    uses_browser: bool,
) -> Vec<EvidenceArtifactSummary> {
    [
        (
            "trace",
            "Runtime trace",
            ArtifactRequirementLevel::Optional,
            "The bridge did not persist the full runtime trace.",
        ),
        (
            "log",
            "Agent log",
            ArtifactRequirementLevel::Conditional,
            "The manager did not persist the agent log tail.",
        ),
        (
            "playwright-trace",
            "Playwright trace",
            ArtifactRequirementLevel::Required,
            "No Playwright trace was captured for this run.",
        ),
        (
            "screenshot",
            "Screenshots",
            ArtifactRequirementLevel::Conditional,
            "No standalone screenshots were captured for this run.",
        ),
    ]
    .into_iter()
    .map(|(kind, label, requirement, fallback_reason)| {
        let applicable = uses_browser || !matches!(kind, "playwright-trace" | "screenshot");
        artifact_summary_item(
            artifacts,
            failure,
            kind,
            label,
            requirement,
            fallback_reason,
            applicable,
        )
    })
    .collect()
}
