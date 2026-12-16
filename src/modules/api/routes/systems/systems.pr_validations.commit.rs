use std::collections::HashSet;

use super::{pull_request, status, storage, PrValidation};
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
                run_id: stored.run.id,
            });
        }
    }
    Ok(worst)
}
