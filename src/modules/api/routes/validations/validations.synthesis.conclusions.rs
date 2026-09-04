use super::StoredRun;

/// Projects a human-readable conclusion from a Flow Run report.
pub(crate) fn conclusion_for_run(stored: &StoredRun) -> String {
    let run = &stored.run;
    let summary = run.agent_summary.as_deref().or(run.report.as_deref());
    let text = summary.unwrap_or("Report evidence needs human review.");
    format!("{}: {}", run.id, super::truncate(text, 160))
}

/// Converts synthesized findings into required human follow-up questions.
pub(crate) fn blockers_and_gaps_to_questions(blockers: &[String], gaps: &[String]) -> Vec<String> {
    blockers
        .iter()
        .chain(gaps.iter())
        .map(|item| format!("What follow-up is needed for {item}?"))
        .collect()
}
