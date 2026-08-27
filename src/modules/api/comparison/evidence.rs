use super::super::{ComparisonEvidenceLink, StoredRun};

/// Returns whether no manager evidence was recorded for a run.
pub(crate) const fn missing_evidence(stored: &StoredRun) -> bool {
    stored.manager_last_result.is_none() && stored.manager_current.is_none()
}

/// Builds evidence-bundle links for current and optional baseline runs.
pub(crate) fn evidence_links(
    current: &StoredRun,
    baseline: Option<&StoredRun>,
) -> Vec<ComparisonEvidenceLink> {
    vec![ComparisonEvidenceLink {
        label: "Evidence Bundle".to_string(),
        current_url: Some(format!("/api/v1/runs/{}/evidence", current.run.id)),
        baseline_url: baseline.map(|stored| format!("/api/v1/runs/{}/evidence", stored.run.id)),
    }]
}
