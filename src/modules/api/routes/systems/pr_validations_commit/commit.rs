use std::collections::HashSet;

use super::{coverage, gate_counts, pull_request, status, storage, PrValidation};
use crate::modules::api::service::evidence_requirements_store::load_requirements;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::load_plan;
use crate::modules::api::service::{
    load_flows_by_ids, routes_web_app_url::run_page_link, systems_route::PrGateApproval, ApiError, AppState,
};

/// Finds the worst verdict of the newest Run of each Flow of one System for one commit.
pub(super) fn verdict_for_commit(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    sha: &str,
    approval: PrGateApproval,
) -> Result<Option<PrValidation>, ApiError> {
    // Never look a System up by repository id alone: another account may link the same repository.
    // Only the newest Run of each Flow counts; the worst of those verdicts decides.
    let mut seen_flows = HashSet::new();
    let mut runs = Vec::new();
    for stored in storage::runs_for_commit(state, repository_id, sha)? {
        if seen_flows.insert(stored.run.flow_id.clone()) {
            runs.push(stored);
        }
    }
    // One query loads the Flows of all these Runs. A missing Flow or another System's Flow is skipped.
    let flow_ids: Vec<String> = runs.iter().map(|stored| stored.run.flow_id.clone()).collect();
    let flows = state.with_db(|db| load_flows_by_ids(db, &flow_ids))?;
    let system_flows: HashSet<String> = flows
        .into_iter()
        .filter(|flow| flow.system_id.as_deref() == Some(system_id))
        .map(|flow| flow.id)
        .collect();
    let mut worst: Option<PrValidation> = None;
    let mut checked = Vec::new();
    for stored in runs {
        if !system_flows.contains(&stored.run.flow_id) {
            continue;
        }
        let verdict = status::verdict(&stored.run, approval);
        checked.push((stored.run.clone(), verdict));
        // Strictly worse only: on a tie the newest Run keeps the answer.
        if worst
            .as_ref()
            .is_none_or(|current| status::severity(verdict) > status::severity(current.status))
        {
            worst = Some(PrValidation {
                status: verdict,
                report_url: run_page_link(state, &stored.run.id),
                pull_request: pull_request::of_run(state, &stored.run.id)?,
                not_applicable_reason: None,
                coverage: Vec::new(),
                coverage_complete: None,
                flows_passed: 0,
                flows_total: 0,
                evidence_satisfied: 0,
                evidence_required: 0,
                run_id: stored.run.id,
            });
        }
    }
    // Log the hold once, for the Run that decided this lookup, not for every Run it checked.
    if let Some(decided) = worst.as_ref() {
        if let Some((run, _)) = checked.iter().find(|(run, _)| run.id == decided.run_id) {
            status::log_held(system_id, run, approval);
        }
    }
    apply_coverage(state, &checked, &mut worst)?;
    Ok(worst)
}

/// Adds the counts of the flows and evidence, the coverage table of the newest saved plan, and lowers
/// the verdict when it is incomplete. A commit whose Runs have no plan predates plans; its verdict
/// stays as the Runs gave it, and its counts come from the checked Runs.
fn apply_coverage(
    state: &AppState,
    checked: &[coverage::Checked],
    worst: &mut Option<PrValidation>,
) -> Result<(), ApiError> {
    let Some(validation) = worst.as_mut() else {
        return Ok(());
    };
    let mut plan = None;
    for (run, _) in checked {
        plan = state.with_db(|db| load_plan(db, &run.id))?;
        if plan.is_some() {
            break;
        }
    }
    let mut flows = Vec::new();
    for flow_id in gate_counts::flow_ids(plan.as_ref(), checked) {
        let needs = state.with_db(|db| load_requirements(db, &flow_id))?;
        flows.push((flow_id, needs));
    }
    gate_counts::fill(validation, &flows, checked);
    if let Some(plan) = plan {
        let items = coverage::evaluate(&plan, checked);
        validation.status = coverage::verdict(validation.status, &items);
        validation.coverage_complete = Some(coverage::complete(&items));
        validation.coverage = items;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::json;

    use super::*;
    use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA, SYSTEM_ID};

    /// Keeps the log text of one test in memory.
    #[derive(Clone, Default)]
    struct LogBuf(Arc<Mutex<Vec<u8>>>);

    impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for LogBuf {
        type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
        fn make_writer(&'writer self) -> Self::Writer {
            self.0.make_writer()
        }
        fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
            self.make_writer()
        }
    }

    /// Two held Runs of two Flows of one decision give one hold log line, not one per Run.
    #[tokio::test(flavor = "multi_thread")]
    async fn two_held_runs_of_one_decision_log_the_hold_once() {
        let (state, _base) = fixture().await;
        state
            .with_db(|db| {
                for flow in ["flow-a", "flow-b"] {
                    let data = json!({"id": flow, "system_id": SYSTEM_ID, "name": flow, "created_at": "2026-11-01T00:00:00Z"}).to_string();
                    db.execute(
                        "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                        &[&flow, &data, &"2026-11-01T00:00:00Z"],
                    )?;
                }
                for (flow, id) in [("flow-a", "run-a"), ("flow-b", "run-b")] {
                    let data = json!({"id": id, "flow_id": flow, "status": "done", "review_decision": "pass", "created_at": "2026-11-02T00:00:00Z"}).to_string();
                    db.execute(
                        "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ($1, $2, $3, $4, '123', 'owner/name', 7, $5)",
                        &[&id, &flow, &data, &"2026-11-02T00:00:00Z", &SHA],
                    )?;
                }
                Ok(())
            })
            .expect("seed");
        let logs = LogBuf::default();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(logs.clone())
            .finish();
        let validation = tracing::subscriber::with_default(subscriber, || {
            tokio::task::block_in_place(|| {
                verdict_for_commit(&state, SYSTEM_ID, "123", SHA, PrGateApproval::HumanReview)
            })
        })
        .expect("lookup");
        let text = String::from_utf8(logs.0.lock().expect("log buffer").clone()).expect("utf8 log");
        assert!(validation.is_some(), "a verdict for the commit");
        assert_eq!(text.matches("PR gate held").count(), 1, "hold log lines: {text}");
    }
}
