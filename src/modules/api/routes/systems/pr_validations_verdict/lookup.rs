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
/// Names the matching repositories, so the caller knows which `repository_id` to send.
pub(crate) fn ambiguous_commit(repositories: &[&str]) -> ApiError {
    ApiError::BadRequest(format!(
        "more than one linked repository has this commit ({}); repository_id is required",
        repositories.join(", ")
    ))
}

/// Refuses an ambiguous commit among the verdicts of the links that have it.
fn ambiguous_among(found: &[(&SystemGithubRepository, Lookup)]) -> ApiError {
    let names: Vec<&str> = found.iter().map(|(link, _)| link.repository.as_str()).collect();
    ambiguous_commit(&names)
}

/// Refuses a lookup above the search limit that no record of the links can decide.
pub(crate) fn too_many_repositories() -> ApiError {
    ApiError::BadRequest(
        "the System links to too many GitHub repositories to search for this commit; repository_id is required".into(),
    )
}

/// Refuses a lookup above the search limit where one linked repository has a recorded not-applicable decision for the
/// commit, but the records do not decide it: the caller must name that repository. The caller may read
/// every link of the System (`list_system_github_repositories` needs the same `ViewSystem` check), so the
/// id is not new information for it.
pub(crate) fn recorded_repository(repository_id: &str) -> ApiError {
    ApiError::RecordedRepository(repository_id.to_string())
}

/// Most linked repositories that one lookup asks GitHub about. Each one needs up to three requests.
pub(crate) const MAX_ASKED_REPOSITORIES: usize = 5;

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
        // A user caller proves no repository name, so the repository id it sent is the one named.
        let repository = repository_id.map(str::to_string);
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
            verdict => found.push((link, verdict)),
        }
    }
    if off == links.len() {
        return Ok(Lookup::EnforcementOff);
    }
    if found.len() > 1 {
        return Err(ambiguous_among(&found));
    }
    // Without the GitHub App no pull request is asked for, so only the records decide.
    if app.is_none() {
        return Ok(found.pop().unwrap_or(Lookup::NoRun));
    }
    // Above the search limit, only records decide. GitHub is not asked.
    if unknown.len() > MAX_ASKED_REPOSITORIES {
        return above_limit_lookup(state, system_id, sha, &links);
    }
    // A repository without a record can still have an open pull request with this head. Without a
    // proven pull request no "not applicable" record matches, so GitHub is asked.
    for link in unknown {
        let (name, id) = (&link.repository, &link.repository_id);
        let pull = commit_pull::open_pull_with_head(state, app, name, id, sha).await?;
        if pull.is_some() {
            found.push((link, commit_verdict(state, system_id, name, id, sha, pull, Some(sha))?));
        }
    }
    if found.len() > 1 {
        return Err(ambiguous_among(&found));
    }
    Ok(found.pop().map_or(Lookup::NoRun, |(_, verdict)| verdict))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_commit_names_the_matching_repositories() {
        let error = ambiguous_commit(&["owner/a", "owner/b"]);
        assert!(matches!(
            &error,
            ApiError::BadRequest(message) if message == "more than one linked repository has this commit (owner/a, owner/b); repository_id is required"
        ));
    }
}
