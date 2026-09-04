use super::{Flow, StoredRun, Validation, ValidationSynthesis};

/// Builds the suite-level report synthesis after all attached Flow Run reports settle.
pub(crate) fn validation_synthesis(
    check: &Validation,
    runs: &[StoredRun],
    flows: &[Flow],
) -> Option<ValidationSynthesis> {
    let attached = super::validations_synthesis_attached_runs::attached_runs(check, runs);
    if attached.is_empty()
        || super::validations_synthesis_attached_runs::synthesis_is_waiting(check, runs)
    {
        return None;
    }
    let blockers = attached
        .iter()
        .copied()
        .filter_map(super::validations_synthesis_findings::blocker_for_run)
        .collect::<Vec<_>>();
    let gaps = attached
        .iter()
        .copied()
        .filter_map(super::validations_synthesis_findings::gap_for_run)
        .collect::<Vec<_>>();
    let conclusions = attached
        .iter()
        .copied()
        .map(super::validations_synthesis_conclusions::conclusion_for_run)
        .collect::<Vec<_>>();
    let open_questions = super::validations_synthesis_conclusions::blockers_and_gaps_to_questions(
        &blockers, &gaps,
    );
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

#[cfg(test)]
#[path = "validations.synthesis_tests.rs"]
mod tests;
