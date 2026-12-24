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
    systems_service::system_github_repository::{
        load_link_for_repository, load_links, SystemGithubRepository,
    },
    systems_route::System,
    ApiError, AppState,
};

#[path = "above_limit.rs"]
mod above_limit;
use above_limit::above_limit_lookup;

/// Lists the linked repositories that a request can mean: the named one, or every one.
pub(crate) fn candidate_links(
    state: &AppState,
    system_id: &str,
    repository_id: Option<&str>,
) -> Result<Vec<SystemGithubRepository>, ApiError> {
    match repository_id {
        Some(id) => Ok(load_link_for_repository(state, system_id, id)?.into_iter().collect()),
        None => load_links(state, system_id),
    }
}

/// Refuses a commit that more than one linked repository has, so no caller gets the wrong verdict.
pub(crate) fn ambiguous_commit() -> ApiError {
    ApiError::BadRequest(
        "more than one linked repository has this commit; repository_id is required".into(),
    )
}

/// Refuses a lookup above the search limit that no record of the links can decide.
pub(crate) fn too_many_repositories() -> ApiError {
    ApiError::BadRequest(
        "the System links to too many GitHub repositories to search for this commit; repository_id is required".into(),
    )
}

/// Most linked repositories that one lookup asks GitHub about. Each one needs up to three requests.
const MAX_ASKED_REPOSITORIES: usize = 5;

/// Reads the verdict for a user caller. System ABAC decides access; the repository is one of the System's links.
/// A user token proves no pull request, so when no Run or decision records the commit, the GitHub App
/// finds the open pull request with this head. That number and head then go through the same
/// carry-over as the GitHub Actions caller, so both callers read the same verdict for a commit.
pub(super) async fn user_lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: &str,
    repository_id: Option<&str>,
    app: Option<&GithubAppConfig>,
) -> Result<Lookup, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    let links = candidate_links(state, system_id, repository_id)?;
    if links.is_empty() {
        let repository = String::new();
        return Ok(Lookup::NotLinked { repository });
    }
    let (mut found, mut unknown, mut off) = (Vec::new(), Vec::new(), 0);
    for link in &links {
        let (name, id) = (&link.repository, &link.repository_id);
        match commit_verdict(state, system_id, name, id, sha, None, None)? {
            // This answer does not prove that the repository has the commit.
            Lookup::EnforcementOff => {
                off += 1;
                unknown.push(link);
            }
            Lookup::NoRun => unknown.push(link),
            verdict => found.push(verdict),
        }
    }
    if off == links.len() {
        return Ok(Lookup::EnforcementOff);
    }
    if found.len() > 1 {
        return Err(ambiguous_commit());
    }
    // Above the search limit, records decide first.
    if app.is_some() && unknown.len() > MAX_ASKED_REPOSITORIES {
        return above_limit_lookup(state, system_id, sha, app, &links).await;
    }
    // A repository without a record can still have an open pull request with this head. Without a
    // proven pull request no "not applicable" record matches, so GitHub is asked.
    let verdict = asked_verdict(state, system_id, sha, app, &unknown, found).await?;
    Ok(verdict.unwrap_or(Lookup::NoRun))
}
/// Asks GitHub which of `links` has an open pull request with this head, and reads each such
/// verdict. Gives the one verdict of `found` and these, or `None` when there is none.
async fn asked_verdict(
    state: &AppState,
    system_id: &str,
    sha: &str,
    app: Option<&GithubAppConfig>,
    links: &[&SystemGithubRepository],
    mut found: Vec<Lookup>,
) -> Result<Option<Lookup>, ApiError> {
    for link in links {
        let (name, id) = (&link.repository, &link.repository_id);
        let pull = commit_pull::open_pull_with_head(state, app, name, id, sha).await?;
        if pull.is_some() {
            found.push(commit_verdict(state, system_id, name, id, sha, pull, Some(sha))?);
        }
    }
    if found.len() > 1 {
        return Err(ambiguous_commit());
    }
    Ok(found.pop())
}

/// Reads the verdict of a commit that no link has a record of, above the search limit. Only a link
/// with the gate on that keeps approvals can give such a commit a verdict, so only those are asked.
/// Known limit: a repository that shares the commit (a fork or a mirror) but is not asked here
/// is not seen, so the answer can come from an asked one.
async fn carried_lookup(
    state: &AppState,
    system_id: &str,
    sha: &str,
    app: Option<&GithubAppConfig>,
    system: &System,
    links: &[SystemGithubRepository],
) -> Result<Lookup, ApiError> {
    let carrying: Vec<&SystemGithubRepository> = links
        .iter()
        .filter(|link| {
            let values = link.effective_system(system.clone());
            values.pr_gate_enforcement && !values.approval_scope.dismisses_stale_approvals()
        })
        .collect();
    let count = carrying.len();
    tracing::info!(system_id, sha, count, "no record decides above the search limit; only links that keep approvals count");
    if carrying.len() > MAX_ASKED_REPOSITORIES {
        return Err(too_many_repositories());
    }
    let verdict = asked_verdict(state, system_id, sha, app, &carrying, Vec::new()).await?;
    verdict.ok_or_else(too_many_repositories)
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
    let system = match direct_verdict(state, &system_id, repository, repository_id, sha)
        .map_err(stored_data)?
    {
        ControlFlow::Break(found) => return Ok(found),
        ControlFlow::Continue(system) => system,
    };
    // Same order as the GitHub Actions caller: a decision on this commit comes before any carry-over.
    if let Some(reason) = not_applicable_for(state, &system, repository_id, pr_number, sha)
        .map_err(stored_data)?
    {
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
    )
    .map_err(stored_data)?;
    if let Some(validation) = earlier {
        return Ok(Lookup::Found(validation));
    }
    let reason = earlier_not_applicable(state, &system, repository_id, pr_number, sha, pr_head)
        .map_err(stored_data)?;
    Ok(reason.map_or(Lookup::NoRun, Lookup::NotApplicable))
}

/// A decode failure here comes from a stored row, never from the request.
fn stored_data(error: ApiError) -> ApiError {
    match error {
        ApiError::Serde(cause) => ApiError::StoredData(cause),
        other => other,
    }
}
