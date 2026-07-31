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

/// Builds metadata for one concrete artifact reported by the runtime manager.
fn artifact_reference(stored: &StoredRun, artifact: &Value) -> ArtifactReference {
    let kind = artifact
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("artifact");
    let name = artifact.get("name").and_then(Value::as_str).unwrap_or(kind);
    let url = artifact
        .get("url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    ArtifactReference {
        artifact_id: format!("{}-{name}", stored.run.id),
        kind: kind.to_string(),
        label: name.to_string(),
        requirement: requirement_for(kind),
        purpose: purpose_for(kind),
        status: if url.is_some() {
            EvidenceArtifactStatus::Ready
        } else {
            EvidenceArtifactStatus::Missing
        },
        object_key: url
            .as_ref()
            .map(|_| format!("runs/{}/{name}", stored.run.id)),
        content_type: artifact
            .get("content_type")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        url,
        retention_status: ArtifactRetentionStatus::Retained,
        reason: None,
        cited_by: Vec::new(),
    }
}

/// Builds metadata for missing conditional evidence.
fn missing_conditional(stored: &StoredRun, kind: &str, label: &str) -> ArtifactReference {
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
    }
}

/// Classifies requirement level by artifact kind.
fn requirement_for(kind: &str) -> ArtifactRequirementLevel {
    match kind {
        "playwright-trace" => ArtifactRequirementLevel::Required,
        "log" | "screenshot" => ArtifactRequirementLevel::Conditional,
        _ => ArtifactRequirementLevel::Optional,
    }
}

/// Classifies product purpose by artifact kind.
fn purpose_for(kind: &str) -> ArtifactPurpose {
    if kind == "trace" {
        ArtifactPurpose::Debug
    } else {
        ArtifactPurpose::Review
    }
}
