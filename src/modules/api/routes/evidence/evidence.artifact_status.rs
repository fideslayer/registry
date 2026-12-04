use super::{
    ArtifactReference, ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary,
};

/// Derives the top-level artifact persistence status.
pub(crate) fn artifact_status(
    manifest: &[ArtifactReference],
    summary: &[EvidenceArtifactSummary],
) -> EvidenceArtifactStatus {
    if summary.iter().any(|item| {
        item.requirement == ArtifactRequirementLevel::Required
            && item.status != EvidenceArtifactStatus::Ready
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
            item.requirement == ArtifactRequirementLevel::Conditional
                && item.status != EvidenceArtifactStatus::Ready
        })
    {
        return EvidenceArtifactStatus::Warning;
    }
    EvidenceArtifactStatus::Ready
}
