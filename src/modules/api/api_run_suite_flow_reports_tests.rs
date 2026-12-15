#[path = "api_run_suite_flow_reports_fixtures.rs"]
mod fixtures;

use super::*;
use fixtures::{flow, run, step, suite};

#[test]
fn synthesis_groups_steps_per_flow_and_orders_failed_flows() {
    let steps = vec![
        step("open", StepStatus::Passed, Some(100)),
        step("pay", StepStatus::Failed, Some(250)),
        step("receipt", StepStatus::Skipped, None),
    ];
    let runs = [
        run(
            "flow-a",
            RunStatus::Done,
            Some(vec![step("open", StepStatus::Passed, None)]),
        ),
        run("flow-b", RunStatus::Done, Some(steps.clone())),
        run("flow-c", RunStatus::Failed, None),
    ];
    let check = suite(&["flow-a", "flow-b", "flow-c", "flow-d"], &runs);
    let flows = [flow("flow-a"), flow("flow-b"), flow("flow-c")];

    let synthesis = run_suite_synthesis(&check, &runs, &flows).unwrap();

    assert_eq!(synthesis.failed_flow_ids, vec!["flow-b", "flow-c"]);
    assert_eq!(synthesis.flows.len(), 3);
    let passed = &synthesis.flows[0];
    let failed = &synthesis.flows[1];
    let stopped = &synthesis.flows[2];
    assert_eq!(
        (passed.verdict, passed.steps_passed, passed.steps_total),
        (FlowReportVerdict::Passed, 1, 1)
    );
    assert_eq!(failed.verdict, FlowReportVerdict::Failed);
    assert_eq!((failed.steps_passed, failed.steps_total), (1, 3));
    assert_eq!(failed.failed_step_key.as_deref(), Some("pay"));
    assert_eq!(failed.time_to_failure_ms, Some(350));
    assert_eq!(failed.steps, steps);
    assert_eq!(failed.agent_text.as_deref(), Some("flow-b text"));
    assert_eq!(
        (
            stopped.verdict,
            stopped.failed_step_key.clone(),
            stopped.time_to_failure_ms
        ),
        (FlowReportVerdict::Failed, None, None)
    );
    assert_eq!(stopped.flow_name, "Flow flow-c");
}
