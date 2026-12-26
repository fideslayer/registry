use super::*;
use RunProgressState::{Active, Blocked, Complete, Pending};

/// Builds a run of one status and returns the state of each progress step.
fn states(status: RunStatus, runtime: bool, report: bool, evidence: bool) -> Vec<RunProgressState> {
    let stored = StoredRun {
        run: Run {
            status,
            report: report.then(|| "Partial report.".to_string()),
            ..run_for_test()
        },
        manager_last_result: runtime.then(|| serde_json::json!({ "status": "exited" })),
        ..stored_run_for_test()
    };
    let summary = evidence.then(|| EvidenceArtifactSummary {
        kind: "screenshot".to_string(),
        label: "Checkout screenshot".to_string(),
        status: EvidenceArtifactStatus::Ready,
        requirement: ArtifactRequirementLevel::Conditional,
        url: Some("/artifacts/run/screenshots/checkout.png".to_string()),
        reason: None,
    });
    run_progress(&stored, &summary.into_iter().collect::<Vec<_>>(), &[])
        .into_iter()
        .map(|item| item.state)
        .collect()
}

#[test]
/// An early end blocks the report step, and no step stays active.
fn early_end_blocks_the_report_step() {
    for status in [RunStatus::Failed, RunStatus::Blocked, RunStatus::Stopped] {
        assert_eq!(
            states(status, true, true, true),
            [Complete, Complete, Complete, Complete, Blocked],
            "{status:?} with report and evidence"
        );
        assert_eq!(
            states(status, true, true, false),
            [Complete, Complete, Complete, Blocked, Blocked],
            "{status:?} with report, without evidence"
        );
        assert_eq!(
            states(status, true, false, false),
            [Complete, Complete, Blocked, Pending, Blocked],
            "{status:?} without report or evidence"
        );
    }
}

#[test]
/// A done run has no active step, and a missing step stays pending.
fn done_run_has_no_active_step() {
    assert_eq!(
        states(RunStatus::Done, true, true, true),
        [Complete, Complete, Complete, Complete, Complete]
    );
    assert_eq!(
        states(RunStatus::Done, true, true, false),
        [Complete, Complete, Complete, Pending, Complete]
    );
    assert_eq!(
        states(RunStatus::Done, false, true, false),
        [Complete, Pending, Complete, Pending, Complete]
    );
}

#[test]
/// A partial report of a running run does not complete the report step.
fn partial_report_of_a_running_run_is_not_complete() {
    assert_eq!(
        states(RunStatus::Running, true, true, true),
        [Complete, Complete, Complete, Complete, Active]
    );
    assert_eq!(
        states(RunStatus::Running, true, true, false),
        [Complete, Complete, Complete, Active, Pending]
    );
}

#[test]
/// A run that has not started waits on the agent.
fn run_that_has_not_started_waits_on_the_agent() {
    for status in [RunStatus::Ready, RunStatus::Initializing] {
        assert_eq!(
            states(status, false, false, false),
            [Complete, Active, Pending, Pending, Pending],
            "{status:?} without runtime"
        );
    }
}
