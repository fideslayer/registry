use super::{
    ArtifactPurpose, ArtifactReference, ArtifactRequirementLevel, ArtifactRetentionStatus,
    EvidenceArtifactStatus, StoredRun,
};

/// Builds metadata for virtual required artifacts that live in run history.
pub(super) fn virtual_artifact(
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
        flow_id: stored.run.flow_id.clone(),
        step_keys: Vec::new(),
    }
}

/// Builds metadata for missing conditional evidence.
pub(super) fn missing_conditional(
    stored: &StoredRun,
    kind: &str,
    label: &str,
) -> ArtifactReference {
    ArtifactReference {
        artifact_id: format!("{}-{kind}-missing", stored.run.id),
        kind: kind.to_string(),
        label: label.to_string(),
        requirement: ArtifactRequirementLevel::Conditional,
        purpose: ArtifactPurpose::Review,
        status: EvidenceArtifactStatus::Missing,
        object_key: None,
        content_type: None,
        url: None,
        retention_status: ArtifactRetentionStatus::Missing,
        reason: Some(format!("{label} missing for degraded run")),
        cited_by: Vec::new(),
        flow_id: stored.run.flow_id.clone(),
        step_keys: Vec::new(),
    }
}
