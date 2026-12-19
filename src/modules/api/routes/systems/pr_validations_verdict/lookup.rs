use std::ops::ControlFlow;

use axum::http::HeaderMap;

use super::super::{
    carry_over, commit_pull,
    linked_system::direct_verdict,
    not_applicable_read::{earlier_not_applicable, not_applicable_for},
};
use super::Lookup;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    flows_route_service::access_policy::SystemAction, normalized_system_id, require_system_action,
    systems_service::system_github_repository::load_link, ApiError, AppState,
};

/// Reads the verdict for a user caller. System ABAC decides access; the repository is the System's link.
/// A user token proves no pull request, so when no Run or decision records the commit, the GitHub App
/// finds the open pull request with this head. That number and head then go through the same
/// carry-over as the GitHub Actions caller, so both callers read the same verdict for a commit.
pub(super) async fn user_lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: &str,
    app: Option<&GithubAppConfig>,
) -> Result<Lookup, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    let Some(link) = load_link(state, system_id)? else {
        return Ok(Lookup::NotLinked {
            repository: String::new(),
        });
    };
    let (repository, repository_id) = (&link.repository, &link.repository_id);
    let direct = commit_verdict(state, system_id, repository, repository_id, sha, None, None)?;
    // Without a proven pull request no "not applicable" record matches, so only a miss goes on.
    if !matches!(direct, Lookup::NoRun) {
        return Ok(direct);
    }
    let pull = commit_pull::open_pull_with_head(state, app, repository, repository_id, sha).await;
    let Some(pr_number) = pull else {
        return Ok(direct);
    };
    commit_verdict(
        state,
        system_id,
        repository,
        repository_id,
        sha,
        Some(pr_number),
        Some(sha),
    )
}

/// Finds the verdict of one System for one commit. Callers pass a repository id that a
/// verified token proved, never one taken from the request. `pr_head` is the PR head that
/// the GitHub App confirmed; `None` means unconfirmed, so no approval carries over.
pub(crate) fn commit_verdict(
    state: &AppState,
    system_id: &str,
    repository: &str,
    repository_id: &str,
    sha: &str,
    // PR number proven by the verified token
    pr_number: Option<u64>,
    pr_head: Option<&str>,
) -> Result<Lookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let system = match direct_verdict(state, &system_id, repository, repository_id, sha)? {
        ControlFlow::Break(found) => return Ok(found),
        ControlFlow::Continue(system) => system,
    };
    // Same order as the GitHub Actions caller: a decision on this commit comes before any carry-over.
    if let Some(reason) = not_applicable_for(state, &system, repository_id, pr_number, sha)? {
        return Ok(Lookup::NotApplicable(reason));
    }
    let earlier = carry_over::earlier_approval(
        state,
        &system_id,
        repository_id,
        pr_number,
        sha,
        pr_head,
        &system,
    )?;
    if let Some(validation) = earlier {
        return Ok(Lookup::Found(validation));
    }
    let reason = earlier_not_applicable(state, &system, repository_id, pr_number, sha, pr_head)?;
    Ok(reason.map_or(Lookup::NoRun, Lookup::NotApplicable))
}
