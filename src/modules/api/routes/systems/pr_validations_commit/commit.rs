use std::collections::HashSet;

use super::{coverage, pull_request, status, storage, PrValidation};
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
                run_id: stored.run.id,
            });
        }
    }
    apply_coverage(state, &checked, &mut worst)?;
    Ok(worst)
}

/// Adds the coverage table of the newest saved plan and lowers the verdict when it is incomplete.
/// A commit whose Runs have no plan predates plans; its verdict stays as the Runs gave it.
fn apply_coverage(
    state: &AppState,
    checked: &[coverage::Checked],
    worst: &mut Option<PrValidation>,
) -> Result<(), ApiError> {
    let Some(validation) = worst.as_mut() else {
        return Ok(());
    };
    for (run, _) in checked {
        let plan = state.with_db(|db| load_plan(db, &run.id))?;
        if let Some(plan) = plan {
            let items = coverage::evaluate(&plan, checked);
            validation.status = coverage::verdict(validation.status, &items);
            validation.coverage_complete = Some(coverage::complete(&items));
            validation.coverage = items;
            break;
        }
    }
    Ok(())
}
