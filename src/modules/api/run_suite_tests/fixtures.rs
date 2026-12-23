use super::*;

pub(super) fn flow(id: &str) -> Flow {
    Flow {
        system_id: None,
        id: id.to_string(),
        name: format!("Flow {id}"),
        instructions: String::new(),
        mermaid_flowchart: String::new(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    }
}

pub(super) fn step(key: &str, status: StepStatus, duration_ms: Option<u64>) -> RunStepResult {
    RunStepResult {
        key: key.to_string(),
        status,
        duration_ms,
        note: None,
        evidence: Vec::new(),
        evidence_kinds: Vec::new(),
    }
}

pub(super) fn run(
    flow_id: &str,
    status: RunStatus,
    steps: Option<Vec<RunStepResult>>,
) -> StoredRun {
    let mut stored = stored_run_for_test();
    stored.run.id = format!("run-{flow_id}");
    stored.run.flow_id = flow_id.to_string();
    stored.run.status = status;
    stored.run.steps = steps;
    stored.run.agent_summary = Some(format!("{flow_id} text"));
    stored
}

/// Builds a ready Run Suite over the given Flow ids and attached Runs.
pub(super) fn suite(flow_ids: &[&str], runs: &[StoredRun]) -> RunSuite {
    RunSuite {
        id: "check".to_string(),
        change_context: serde_json::json!({}),
        environment: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        flow_ids: flow_ids.iter().map(ToString::to_string).collect(),
        run_ids: runs.iter().map(|stored| stored.run.id.clone()).collect(),
        status: RunSuiteStatus::Ready,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    }
}
