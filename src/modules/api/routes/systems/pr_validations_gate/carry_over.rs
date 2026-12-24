use super::{
    auth::GithubActionIdentity, commit::verdict_for_commit, storage, PrValidation, Verdict,
};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_pull_head::pull_request_head,
    systems_route::{ApprovalScope, System},
    ApiError, AppState,
};

/// Reads the PR head through the GitHub App. Skips GitHub when no approval could carry over.
pub(super) async fn confirmed_head(
    state: &AppState,
    app: Option<&GithubAppConfig>,
    identity: &GithubActionIdentity,
    pr_number: Option<u64>,
    scope: ApprovalScope,
) -> Result<Option<String>, ApiError> {
    let Some(pr_number) = pr_number else {
        return Ok(None);
    };
    if scope.dismisses_stale_approvals() {
        return Ok(None);
    }
    let (repository, repository_id) = (&identity.repository, &identity.repository_id);
    Ok(pull_request_head(&state.client, app, repository, repository_id, pr_number).await)
}

/// Returns the approval of the newest earlier commit of the pull request, for a System that keeps approvals.
/// "Newest" means the commit whose first Run is newest. Only its approval carries over, so a newer
/// failed or pending commit blocks carry-over even when an older commit was re-run later.
/// Only Runs of this System's Flows count, so another System's Run on the same PR never blocks it.
/// The approval carries over only when `pr_head`, confirmed by the GitHub App, is the requested commit.
pub(super) fn earlier_approval(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    pr_number: Option<u64>,
    sha: &str,
    pr_head: Option<&str>,
    system: &System,
) -> Result<Option<PrValidation>, ApiError> {
    if pr_head != Some(sha) {
        return Ok(None);
    }
    let Some((previous, validation)) =
        approval_candidate(state, system_id, repository_id, pr_number, sha, system)?
    else {
        return Ok(None);
    };
    tracing::info!(
        system_id,
        repository_id,
        pr_number,
        sha,
        earlier_sha = previous.as_str(),
        run_id = validation.run_id.as_str(),
        "reused earlier PR approval"
    );
    Ok(Some(validation))
}

/// Finds the earlier commit whose approval could carry over, with that approval, without the PR head check.
/// Reads only the database. Returns the earlier commit and its approval.
pub(super) fn approval_candidate(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    pr_number: Option<u64>,
    sha: &str,
    system: &System,
) -> Result<Option<(String, PrValidation)>, ApiError> {
    let Some(pr_number) = pr_number else {
        return Ok(None);
    };
    if system.approval_scope.dismisses_stale_approvals() {
        return Ok(None);
    }
    let Some(previous) =
        storage::latest_pr_head_sha(state, system_id, repository_id, pr_number, sha)?
    else {
        return Ok(None);
    };
    let validation = verdict_for_commit(
        state,
        system_id,
        repository_id,
        &previous,
        system.pr_gate_approval,
    )?
    .filter(|validation| validation.status == Verdict::Approved);
    Ok(validation.map(|validation| (previous, validation)))
}
