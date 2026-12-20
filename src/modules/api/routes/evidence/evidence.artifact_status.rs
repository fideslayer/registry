use super::{
    ArtifactReference, ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary,
};

/// Reports whether a summary item still needs its artifact to be present.
const fn summary_item_pending(item: &EvidenceArtifactSummary) -> bool {
    !matches!(
        item.status,
        EvidenceArtifactStatus::Ready | EvidenceArtifactStatus::NotApplicable
    )
}

/// Derives the top-level artifact persistence status.
pub(crate) fn artifact_status(
    manifest: &[ArtifactReference],
    summary: &[EvidenceArtifactSummary],
) -> EvidenceArtifactStatus {
    if summary.iter().any(|item| {
        item.requirement == ArtifactRequirementLevel::Required && summary_item_pending(item)
    }) {
        return EvidenceArtifactStatus::Blocked;
    }
    if manifest.iter().any(|item| {
        item.requirement == ArtifactRequirementLevel::Required
            && item.status != EvidenceArtifactStatus::Ready
    }) {
        return EvidenceArtifactStatus::Blocked;
    }
    if manifest
        .iter()
        .any(|item| item.status != EvidenceArtifactStatus::Ready)
        || summary.iter().any(|item| {
            item.requirement == ArtifactRequirementLevel::Conditional && summary_item_pending(item)
        })
    {
        return EvidenceArtifactStatus::Warning;
    }
    EvidenceArtifactStatus::Ready
}
