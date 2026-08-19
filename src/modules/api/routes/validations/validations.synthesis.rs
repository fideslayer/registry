use super::{Flow, RunStatus, StoredRun, Validation, ValidationStatus, ValidationSynthesis};

/// Builds the suite-level report synthesis after all attached Flow Run reports settle.
pub(crate) fn validation_synthesis(
    check: &Validation,
    runs: &[StoredRun],
    flows: &[Flow],
) -> Option<ValidationSynthesis> {
    let attached = attached_runs(check, runs);
    if attached.is_empty() || synthesis_is_waiting(check, runs) {
        return None;
    }
    let blockers = attached
        .iter()
        .copied()
        .filter_map(blocker_for_run)
        .collect::<Vec<_>>();
    let gaps = attached
        .iter()
        .copied()
        .filter_map(gap_for_run)
        .collect::<Vec<_>>();
    let conclusions = attached
        .iter()
        .copied()
        .map(conclusion_for_run)
        .collect::<Vec<_>>();
    let open_questions = blockers_and_gaps_to_questions(&blockers, &gaps);
    let run_report_count = attached.len();
    Some(ValidationSynthesis {
        summary: format!(
            "Agent synthesis prepared a full Release Report from {run_report_count} Flow Run reports across {} selected flows.",
            check.flow_ids.len()
        ),
        run_report_count,
        flow_count: check.flow_ids.len(),
        conclusions,
        blockers,
        gaps,
        open_questions,
        evidence_matrix: super::evidence_matrix(check, &attached, flows),
    })
}

/// Performs the `synthesis_is_waiting` internal operation.
fn synthesis_is_waiting(check: &Validation, runs: &[StoredRun]) -> bool {
    matches!(
        super::validation_status(check, runs),
        ValidationStatus::Pending | ValidationStatus::Running
    )
}

/// Performs the `attached_runs` internal operation.
fn attached_runs<'run>(check: &Validation, runs: &'run [StoredRun]) -> Vec<&'run StoredRun> {
    check
        .run_ids
        .iter()
        .filter_map(|id| runs.iter().find(|stored| stored.run.id == *id))
        .collect()
}

/// Performs the `blocker_for_run` internal operation.
fn blocker_for_run(stored: &StoredRun) -> Option<String> {
    let run = &stored.run;
    if run.review_decision == Some(super::ReviewDecision::Block) || run.status == RunStatus::Blocked
    {
        let bucket = run
            .blocked_bucket
            .as_deref()
            .unwrap_or("blocked")
            .replace('_', " ");
        return Some(format!("{}: {bucket}", run.id));
    }
    None
}

/// Performs the `gap_for_run` internal operation.
fn gap_for_run(stored: &StoredRun) -> Option<String> {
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

/// Performs the `conclusion_for_run` internal operation.
fn conclusion_for_run(stored: &StoredRun) -> String {
    let run = &stored.run;
    let summary = run.agent_summary.as_deref().or(run.report.as_deref());
    let text = summary.unwrap_or("Report evidence needs human review.");
    format!("{}: {}", run.id, super::truncate(text, 160))
}

/// Performs the `blockers_and_gaps_to_questions` internal operation.
fn blockers_and_gaps_to_questions(blockers: &[String], gaps: &[String]) -> Vec<String> {
    blockers
        .iter()
        .chain(gaps.iter())
        .map(|item| format!("What follow-up is needed for {item}?"))
        .collect()
}

#[cfg(test)]
#[path = "validations.synthesis_tests.rs"]
mod tests;
