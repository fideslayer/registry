use super::evidence_progress_item::progress_item;
use super::{
    EvidenceArtifactStatus, EvidenceArtifactSummary, RunProgressItem, RunProgressPhase, RunStatus,
    RunTimelineEvent, StoredRun,
};
use super::evidence_progress_presentation::{report_detail, report_label};
use super::evidence_progress_proofs::{evidence_proof, latest_timeline_label, runtime_proof};
use super::evidence_progress_states::decorate_progress;
/// Projects persisted Run state into goal-language review progress.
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
        progress_item(
            RunProgressPhase::Queued,
            "Queued",
            "Run created from the selected Flow.",
            true,
            Some(stored.run.created_at.clone()),
        ),
        progress_item(
            RunProgressPhase::StartingAgent,
            "Starting agent",
            "Runtime manager is preparing the agent container.",
            has_runtime,
            runtime_proof(stored),
        ),
        progress_item(
            RunProgressPhase::RunningChecks,
            "Running checks",
            "Agent is executing the Flow goal against the site URL.",
            has_checks,
            latest_timeline_label(timeline),
        ),
        progress_item(
            RunProgressPhase::CollectingEvidence,
            "Collecting evidence",
            "Screenshots, traces, logs, and Report answers are being gathered.",
            has_evidence,
            evidence_proof(artifact_summary),
        ),
        progress_item(
            RunProgressPhase::ReportReady,
            report_label(stored.run.status),
            report_detail(stored.run.status, has_report),
            has_report || terminal,
            stored.run.agent_summary.clone(),
        ),
    ];
    decorate_progress(items, blocked)
}
