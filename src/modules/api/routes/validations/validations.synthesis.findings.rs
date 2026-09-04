use super::{ReviewDecision, RunStatus, StoredRun};

/// Projects the blocking reason, if any, from a Flow Run.
pub(crate) fn blocker_for_run(stored: &StoredRun) -> Option<String> {
    let run = &stored.run;
    if run.review_decision == Some(ReviewDecision::Block) || run.status == RunStatus::Blocked {
        let bucket = run
            .blocked_bucket
            .as_deref()
            .unwrap_or("blocked")
            .replace('_', " ");
        return Some(format!("{}: {bucket}", run.id));
    }
    None
}

/// Projects an incomplete-report gap, if any, from a Flow Run.
pub(crate) fn gap_for_run(stored: &StoredRun) -> Option<String> {
    let run = &stored.run;
    if matches!(run.status, RunStatus::Failed | RunStatus::Stopped) {
        return Some(format!(
            "{}: run ended before a complete report was ready",
            run.id
        ));
    }
    if run.agent_summary.is_none() && run.report.is_none() && run.report_answers.is_none() {
        return Some(format!("{}: missing Flow Run report evidence", run.id));
    }
    None
}
