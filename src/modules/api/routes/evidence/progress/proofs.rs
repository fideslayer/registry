use super::{
    ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, RunTimelineEvent,
    StoredRun, Value,
};

/// Extracts runtime status proof from manager snapshots.
pub(crate) fn runtime_proof(stored: &StoredRun) -> Option<String> {
    stored
        .manager_current
        .as_ref()
        .or(stored.manager_last_result.as_ref())
        .and_then(|value| value.get("status").and_then(Value::as_str))
        .map(ToString::to_string)
}

/// Finds the latest timeline label as running-checks proof.
pub(crate) fn latest_timeline_label(timeline: &[RunTimelineEvent]) -> Option<String> {
    timeline.last().map(|event| event.label.clone())
}

/// Counts ready required or conditional evidence items as collection proof.
pub(crate) fn evidence_proof(summary: &[EvidenceArtifactSummary]) -> Option<String> {
    let review_items = summary
        .iter()
        .filter(|item| {
            item.requirement != ArtifactRequirementLevel::Optional
                && item.status != EvidenceArtifactStatus::NotApplicable
        })
        .collect::<Vec<_>>();
    let ready = review_items
        .iter()
        .filter(|item| item.status == EvidenceArtifactStatus::Ready)
        .count();
    (!review_items.is_empty()).then(|| {
        format!(
            "{ready}/{} required evidence items ready",
            review_items.len()
        )
    })
}
