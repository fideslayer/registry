use super::{commit::verdict_for_commit, storage, PrValidation, Verdict};
use crate::modules::api::service::{
    systems_repository::dismisses_stale_approvals, systems_route::PrGateApproval, ApiError,
    AppState,
};

/// Returns the approval of the newest earlier commit of the pull request, for a System that keeps approvals.
/// Only approvals carry over: a failed, rejected or pending earlier commit leaves the new commit to run.
pub(super) fn earlier_approval(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    pr_number: Option<u64>,
    sha: &str,
    approval: PrGateApproval,
) -> Result<Option<PrValidation>, ApiError> {
    let Some(pr_number) = pr_number else {
        return Ok(None);
    };
    if dismisses_stale_approvals(state, system_id)? {
        return Ok(None);
    }
    let Some(previous) = storage::latest_pr_head_sha(state, repository_id, pr_number, sha)? else {
        return Ok(None);
    };
    let validation = verdict_for_commit(state, system_id, repository_id, &previous, approval)?
        .filter(|validation| validation.status == Verdict::Approved);
    if let Some(validation) = &validation {
        tracing::info!(
            system_id,
            repository_id,
            pr_number,
            sha,
            earlier_sha = previous.as_str(),
            run_id = validation.run_id.as_str(),
            "reused earlier PR approval"
        );
    }
    Ok(validation)
}
