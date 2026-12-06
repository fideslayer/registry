use axum::http::HeaderMap;

use super::super::{
    carry_over, commit::verdict_for_commit, not_applicable_read::not_applicable_for,
};
use super::Lookup;
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, normalized_system_id, require_system_action,
    systems_service::load_system, systems_service::system_github_repository::load_link, ApiError,
    AppState,
};

/// Reads the verdict for a user caller. System ABAC decides access; the repository is the System's link.
pub(super) async fn user_lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: &str,
) -> Result<Lookup, ApiError> {
    require_system_action(state, headers, system_id, SystemAction::ViewSystem).await?;
    let Some(link) = load_link(state, system_id)? else {
        return Ok(Lookup::NotLinked {
            repository: String::new(),
        });
    };
    commit_verdict(
        state,
        system_id,
        &link.repository,
        &link.repository_id,
        sha,
        None,
        None,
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
    let linked = load_link(state, &system_id)?;
    if linked.is_none_or(|link| link.repository_id != repository_id) {
        return Ok(Lookup::NotLinked {
            repository: repository.to_string(),
        });
    }
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    if !system.pr_gate_enforcement {
        return Ok(Lookup::EnforcementOff);
    }
    let approval = system.pr_gate_approval;
    if let Some(validation) = verdict_for_commit(state, &system_id, repository_id, sha, approval)? {
        return Ok(Lookup::Found(validation));
    }
    let earlier = carry_over::earlier_approval(
        state,
        &system_id,
        repository_id,
        pr_number,
        sha,
        pr_head,
        approval,
    )?;
    if let Some(validation) = earlier {
        return Ok(Lookup::Found(validation));
    }
    let reason = not_applicable_for(state, &system, repository_id, pr_number, sha)?;
    Ok(reason.map_or(Lookup::NoRun, Lookup::NotApplicable))
}
