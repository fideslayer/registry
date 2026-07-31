use super::{
    ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, RunProgressItem,
    RunProgressPhase, RunProgressState, RunStatus, RunTimelineEvent, StoredRun, Value,
};

/// Run progress operation for the product API server.
pub(crate) fn run_progress(
    stored: &StoredRun,
    artifact_summary: &[EvidenceArtifactSummary],
    timeline: &[RunTimelineEvent],
) -> Vec<RunProgressItem> {
    let terminal = matches!(
        stored.run.status,
        RunStatus::Done | RunStatus::Blocked | RunStatus::Failed | RunStatus::Stopped
    );
    let blocked = matches!(
        stored.run.status,
        RunStatus::Blocked | RunStatus::Failed | RunStatus::Stopped
    );
    let has_report = stored.run.report.is_some()
        || stored.run.report_answers.is_some()
        || stored.run.agent_result.is_some();
    let has_runtime = stored.manager_current.is_some()
        || stored.manager_last_result.is_some()
        || timeline.iter().any(|event| event.source == "agent_log");
    let has_checks = stored.run.status == RunStatus::Running
        || has_report
        || timeline
            .iter()
            .any(|event| event.source == "agent_log" || event.source == "manager");
    let has_evidence = artifact_summary
        .iter()
        .any(|item| item.status == EvidenceArtifactStatus::Ready);

    let items = vec![
        item(
            RunProgressPhase::Queued,
            "Queued",
            "Run created from the selected Flow.",
            true,
            Some(stored.run.created_at.clone()),
        ),
        item(
            RunProgressPhase::StartingAgent,
            "Starting agent",
            "Runtime manager is preparing the agent container.",
            has_runtime,
            runtime_proof(stored),
        ),
        item(
            RunProgressPhase::RunningChecks,
            "Running checks",
            "Agent is executing the Flow goal against the site URL.",
            has_checks,
            latest_timeline_label(timeline),
        ),
        item(
            RunProgressPhase::CollectingEvidence,
            "Collecting evidence",
            "Screenshots, traces, logs, and Report answers are being gathered.",
            has_evidence,
            evidence_proof(artifact_summary),
        ),
        item(
            RunProgressPhase::ReportReady,
            report_label(stored.run.status),
            report_detail(stored.run.status, has_report),
            has_report || terminal,
            stored.run.agent_summary.clone(),
        ),
    ];
    decorate_progress(items, blocked)
}

/// Builds a progress item with its completion flag.
fn item(
    phase: RunProgressPhase,
    label: &str,
    detail: &str,
    done: bool,
    proof: Option<String>,
) -> (RunProgressItem, bool) {
    (
        RunProgressItem {
            phase,
            label: label.to_string(),
            detail: detail.to_string(),
            state: RunProgressState::Pending,
            proof,
        },
        done,
    )
}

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
