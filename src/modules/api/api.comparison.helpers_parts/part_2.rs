/// Meaningful changes operation for the product API server.
pub(crate) fn meaningful_changes(baseline: &Run, current: &Run) -> Vec<MeaningfulChange> {
    let mut changes = Vec::new();
    if baseline.status != current.status {
        changes.push(MeaningfulChange {
            change_type: "status".to_string(),
            label: "Run status changed".to_string(),
            baseline: Some(format!("{:?}", baseline.status).to_ascii_lowercase()),
            current: Some(format!("{:?}", current.status).to_ascii_lowercase()),
        });
    }
    if baseline.agent_result != current.agent_result {
        changes.push(MeaningfulChange {
            change_type: "agent_result".to_string(),
            label: "Agent score changed".to_string(),
            baseline: baseline.agent_result.map(|value| format!("{value:.2}")),
            current: current.agent_result.map(|value| format!("{value:.2}")),
        });
    }
    if baseline.report_answers != current.report_answers {
        changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report answers changed".to_string(),
            baseline: report_question_keys(baseline.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
            current: report_question_keys(current.report_answers.as_ref())
                .map(|keys| keys.join(", ")),
        });
    }
    changes
}

/// Report question keys operation for the product API server.
pub(crate) fn report_question_keys(answers: Option<&Value>) -> Option<Vec<String>> {
    let mut keys = answers?.as_object()?.keys().cloned().collect::<Vec<_>>();
    keys.sort();
    Some(keys)
}

/// Missing evidence operation for the product API server.
pub(crate) const fn missing_evidence(stored: &StoredRun) -> bool {
    stored.manager_last_result.is_none() && stored.manager_current.is_none()
}

/// Recommended action operation for the product API server.
pub(crate) const fn recommended_action(
    verdict: &ComparisonVerdict,
    status: &ComparisonStatus,
) -> RecommendedAction {
    match (verdict, status) {
        (_, ComparisonStatus::Inconclusive) => RecommendedAction::ManualReview,
        (_, ComparisonStatus::Degraded | ComparisonStatus::Partial) => {
            RecommendedAction::Investigate
        }
        (ComparisonVerdict::Regressed, _) => RecommendedAction::BlockRelease,
        (ComparisonVerdict::Improved | ComparisonVerdict::Unchanged, _) => {
            RecommendedAction::NoAction
        }
        (ComparisonVerdict::Inconclusive, _) => RecommendedAction::ManualReview,
    }
}

/// Evidence links operation for the product API server.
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
