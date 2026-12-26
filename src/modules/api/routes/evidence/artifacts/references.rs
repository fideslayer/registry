use super::artifact_virtual::{missing_conditional, virtual_artifact};
use super::{
    purpose_for, requirement_for, ArtifactReference, ArtifactRetentionStatus, EvidenceArtifactStatus,
    StoredRun, Value,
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
    let step_keys = stored
        .run
        .steps
        .iter()
        .flatten()
        .filter(|step| url.as_ref().is_some_and(|url| step.evidence.contains(url)))
        .map(|step| step.key.clone())
        .collect();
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
        flow_id: stored.run.flow_id.clone(),
        step_keys,
    }
}