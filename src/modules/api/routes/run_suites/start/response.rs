use super::{Run, StoredRun, RunSuite, RunSuiteStatus};

/// Builds the persisted Run Suite record for a unified trigger request.
pub(super) fn run_suite_for_request(
    change_context: serde_json::Value,
    environment: super::EnvironmentRef,
    flows: &[super::Flow],
    runs: &[Run],
) -> RunSuite {
    let now = super::now_iso();
    RunSuite {
        id: super::Uuid::new_v4().to_string(),
        change_context,
        environment,
        flow_ids: flows.iter().map(|flow| flow.id.clone()).collect(),
        run_ids: runs.iter().map(|run| run.id.clone()).collect(),
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

/// Projects newly created runs into the storage representation used for status calculation.
pub(super) fn stored_runs_from_runs(runs: &[Run]) -> Vec<StoredRun> {
    runs.iter()
        .cloned()
        .map(|run| StoredRun {
            run,
            manager_current: None,
            manager_last_result: None,
            manager_langsmith: None,
            trace_id: None,
            traceparent: None,
            harness_job_id: None,
            child_results: None,
        })
        .collect()
}
