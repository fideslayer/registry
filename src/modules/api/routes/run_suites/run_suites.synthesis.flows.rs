use super::{
    Flow, FlowReport, FlowReportVerdict, ReviewDecision, Run, RunStatus, RunSuite, StepStatus,
    StoredRun,
};

/// Projects one result per selected Flow that has an attached Run, in suite order.
pub(crate) fn flow_reports(
    check: &RunSuite,
    attached: &[&StoredRun],
    flows: &[Flow],
) -> Vec<FlowReport> {
    check
        .flow_ids
        .iter()
        .filter_map(|flow_id| {
            let run = &attached.iter().find(|stored| stored.run.flow_id == *flow_id)?.run;
            let name = flows.iter().find(|flow| flow.id == *flow_id).map(|flow| &flow.name);
            Some(report(flow_id, name.unwrap_or(flow_id), run))
        })
        .collect()
}

/// Ids of the failed Flows, in the order of `reports`.
pub(crate) fn failed_flow_ids(reports: &[FlowReport]) -> Vec<String> {
    reports
        .iter()
        .filter(|report| report.verdict == FlowReportVerdict::Failed)
        .map(|report| report.flow_id.clone())
        .collect()
}

/// Summarizes one Run as the result of its Flow.
fn report(flow_id: &str, flow_name: &str, run: &Run) -> FlowReport {
    let steps = run.steps.clone().unwrap_or_default();
    let failed_at = steps.iter().position(|step| step.status == StepStatus::Failed);
    let stopped = matches!(
        run.status,
        RunStatus::Failed | RunStatus::Stopped | RunStatus::Blocked
    ) || run.review_decision == Some(ReviewDecision::Block);
    FlowReport {
        flow_id: flow_id.to_string(),
        flow_name: flow_name.to_string(),
        run_id: run.id.clone(),
        verdict: if stopped || failed_at.is_some() {
            FlowReportVerdict::Failed
        } else {
            FlowReportVerdict::Passed
        },
        steps_passed: steps.iter().filter(|step| step.status == StepStatus::Passed).count(),
        steps_total: steps.len(),
        failed_step_key: failed_at.map(|index| steps[index].key.clone()),
        time_to_failure_ms: failed_at
            .map(|index| steps[..=index].iter().filter_map(|step| step.duration_ms).sum()),
        steps,
        agent_text: run.agent_summary.clone(),
    }
}
