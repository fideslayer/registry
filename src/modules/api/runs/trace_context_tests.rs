use super::*;

#[test]
fn startup_task_propagates_adapter_owned_trace_context() {
    let flow = flow_for_test();
    let run = run_for_test();
    let settings = EnvironmentSettings::default();
    let task = startup_task(&flow, &run, &settings, &[]);

    assert_eq!(task["trace_context"]["run_id"], "run-1");
    assert_eq!(task["trace_context"]["flow_id"], "flow-1");
    assert_eq!(task["trace_context"]["trace_id"], adapter_trace_id(&run.id));
    assert_eq!(
        task["trace_context"]["traceparent"],
        adapter_traceparent(&run.id)
    );
}
