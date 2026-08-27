use super::{
    ArtifactPurpose, ArtifactReference, ArtifactRequirementLevel, ArtifactRetentionStatus,
    EvidenceArtifactStatus, EvidenceArtifactSummary, StoredRun, Value,
};

/// Builds durable object-store references for run evidence artifacts.
pub(crate) fn artifact_manifest(
    stored: &StoredRun,
    artifacts: &[Value],
    failure: Option<&Value>,
) -> Vec<ArtifactReference> {
    let mut manifest = vec![
        virtual_artifact(stored, "report", "Report", stored.run.report.is_some()),
        virtual_artifact(stored, "evidence_bundle", "Evidence Bundle", true),
        virtual_artifact(stored, "artifact_manifest", "Artifact manifest", true),
    ];
    manifest.extend(
        artifacts
            .iter()
            .map(|artifact| artifact_reference(stored, artifact)),
    );
    if failure.is_some() && !manifest.iter().any(|item| item.kind == "log") {
        manifest.push(missing_conditional(stored, "log", "Agent log"));
    }
    manifest
}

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

/// Builds metadata for virtual required artifacts that live in run history.
fn virtual_artifact(
    stored: &StoredRun,
    kind: &str,
    label: &str,
    present: bool,
) -> ArtifactReference {
    ArtifactReference {
        artifact_id: format!("{}-{kind}", stored.run.id),
        kind: kind.to_string(),
        label: label.to_string(),
        requirement: ArtifactRequirementLevel::Required,
        purpose: ArtifactPurpose::Review,
        status: if present {
            EvidenceArtifactStatus::Ready
        } else {
            EvidenceArtifactStatus::Missing
        },
        object_key: present.then(|| format!("runs/{}/{kind}", stored.run.id)),
        content_type: Some("application/json".to_string()),
        url: None,
        retention_status: if present {
            ArtifactRetentionStatus::Retained
        } else {
            ArtifactRetentionStatus::Missing
        },
        reason: (!present).then(|| format!("{label} missing")),
        cited_by: Vec::new(),
    }
}
