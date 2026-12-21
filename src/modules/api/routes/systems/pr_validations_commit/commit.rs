use std::collections::HashSet;

use super::{coverage, gate_counts, pull_request, status, storage, PrValidation};
use crate::modules::api::service::evidence_requirements_store::load_requirements;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::load_plan;
use crate::modules::api::service::{
    load_flow, routes_web_app_url::run_page_link, systems_route::PrGateApproval, ApiError, AppState,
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
    let mut worst: Option<PrValidation> = None;
    let mut checked = Vec::new();
    for stored in storage::runs_for_commit(state, repository_id, sha)? {
        if !seen_flows.insert(stored.run.flow_id.clone()) {
            continue;
        }
        let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id))?;
        if flow.and_then(|flow| flow.system_id).as_deref() != Some(system_id) {
            continue;
        }
        let verdict = status::verdict(&stored.run, approval);
        status::log_held(system_id, &stored.run, approval);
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
