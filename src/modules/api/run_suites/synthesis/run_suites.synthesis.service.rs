use super::{Flow, RunSuite, RunSuiteSynthesis, StoredRun};

/// Builds the suite-level report synthesis after all attached Flow Run reports settle.
pub(crate) fn run_suite_synthesis(
    check: &RunSuite,
    runs: &[StoredRun],
    flows: &[Flow],
) -> Option<RunSuiteSynthesis> {
    let attached = super::run_suites_synthesis_attached_runs::attached_runs(check, runs);
    if attached.is_empty()
        || super::run_suites_synthesis_attached_runs::synthesis_is_waiting(check, runs)
    {
        return None;
    }
    let blockers = attached
        .iter()
        .copied()
        .filter_map(super::run_suites_synthesis_findings::blocker_for_run)
        .collect::<Vec<_>>();
    let gaps = attached
        .iter()
        .copied()
        .filter_map(super::run_suites_synthesis_findings::gap_for_run)
        .collect::<Vec<_>>();
    let conclusions = attached
        .iter()
        .copied()
        .map(super::run_suites_synthesis_conclusions::conclusion_for_run)
        .collect::<Vec<_>>();
    let open_questions = super::run_suites_synthesis_conclusions::blockers_and_gaps_to_questions(
        &blockers, &gaps,
    );
    let flow_reports = super::run_suites_synthesis_flows::flow_reports(check, &attached, flows);
    let failed_flow_ids = super::run_suites_synthesis_flows::failed_flow_ids(&flow_reports);
    let run_report_count = attached.len();
    Some(RunSuiteSynthesis {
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
        flows: flow_reports,
        failed_flow_ids,
    })
}

#[cfg(test)]
#[path = "run_suites.synthesis.tests.rs"]
mod tests;
