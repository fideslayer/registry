/// Converts completion booleans into complete/active/pending/blocked states.
fn decorate_progress(items: Vec<(RunProgressItem, bool)>, blocked: bool) -> Vec<RunProgressItem> {
    let active_index = items
        .iter()
        .position(|(_, done)| !done)
        .unwrap_or_else(|| items.len().saturating_sub(1));
    items
        .into_iter()
        .enumerate()
        .map(|(index, (mut item, done))| {
            item.state = if blocked && index == active_index {
                RunProgressState::Blocked
            } else if done {
                RunProgressState::Complete
            } else if index == active_index {
                RunProgressState::Active
            } else {
                RunProgressState::Pending
            };
            item
        })
        .collect()
}

/// Extracts runtime status proof from manager snapshots.
fn runtime_proof(stored: &StoredRun) -> Option<String> {
    stored
        .manager_current
        .as_ref()
        .or(stored.manager_last_result.as_ref())
        .and_then(|value| value.get("status").and_then(Value::as_str))
        .map(ToString::to_string)
}

/// Finds the latest timeline label as running-checks proof.
fn latest_timeline_label(timeline: &[RunTimelineEvent]) -> Option<String> {
    timeline.last().map(|event| event.label.clone())
}

/// Counts ready required/conditional Evidence Bundle items as collection proof.
fn evidence_proof(summary: &[EvidenceArtifactSummary]) -> Option<String> {
    let review_items = summary
        .iter()
        .filter(|item| item.requirement != ArtifactRequirementLevel::Optional)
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

/// Returns the final phase label for this run status.
const fn report_label(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Done => "Report ready",
        RunStatus::Blocked => "Blocked",
        RunStatus::Failed => "Failed",
        RunStatus::Stopped => "Stopped",
        _ => "Report pending",
    }
}

/// Returns the final phase detail for this run status.
const fn report_detail(status: RunStatus, has_report: bool) -> &'static str {
    match status {
        RunStatus::Done => "Report and confidence are ready for human Go/No-Go review.",
        RunStatus::Blocked => "Run found a release blocker that needs review.",
        RunStatus::Failed => "Runtime failed before a complete Report was produced.",
        RunStatus::Stopped => "Run was stopped before completion.",
        _ if has_report => "Partial Report is available while the run finishes.",
        _ => "Waiting for Report and confidence.",
    }
}
