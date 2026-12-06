use axum::http::HeaderMap;

use super::{
    auth, carry_over, commit::verdict_for_commit, head_sha::valid_head_sha,
    not_applicable_read::not_applicable_for, pr_ref::pr_number_from_ref, PrValidation,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, github_app_auth::GithubAppConfig,
    normalized_system_id, require_system_action, systems_service::load_system,
    systems_service::system_github_repository::load_link, ApiError, AppState,
};

/// Result of one verdict lookup, before HTTP mapping.
pub(crate) enum Lookup {
    /// The worst verdict among the newest Run of each Flow of the System for the commit.
    Found(PrValidation),
    /// The verified repository is not linked to the System.
    NotLinked {
        /// GitHub full repository name from the verified token.
        repository: String,
    },
    /// No Run of the System records the commit, but a recorded "not applicable" decision does.
    NotApplicable(String),
    /// The System turned enforcement off: the gate approves without a Run.
    EnforcementOff,
    /// No Run of the System records the commit.
    NoRun,
}

/// Verifies the token, then finds the verdict of one System for one commit.
/// `app` is the GitHub App that confirms the PR head for a carried-over approval.
pub(crate) async fn lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: Option<&str>,
    app: Option<&GithubAppConfig>,
) -> Result<Lookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let sha = sha.filter(|value| valid_head_sha(value)).ok_or_else(|| {
        ApiError::BadRequest("sha must be 40 lowercase hexadecimal characters".to_string())
    })?;
    let identity = match auth::verify(state, headers).await {
        Ok(identity) => identity,
        // Not a GitHub Actions token: a user caller reads the linked repository under System ABAC.
        Err(ApiError::Unauthorized) => {
            return user_lookup(state, headers, &system_id, sha).await;
        }
        Err(error) => return Err(error),
    };
    let pr_number = pr_number_from_ref(&identity.git_ref);
    let (repo, repo_id) = (&identity.repository, &identity.repository_id);
    let direct = commit_verdict(state, &system_id, repo, repo_id, sha, pr_number, None)?;
    if !matches!(direct, Lookup::NoRun) {
        return Ok(direct);
    }
    // The GitHub App is asked only when no Run records the requested commit.
    let pr_head = carry_over::confirmed_head(state, app, &system_id, &identity, pr_number).await?;
    commit_verdict(
        state,
        &system_id,
        repo,
        repo_id,
        sha,
        pr_number,
        pr_head.as_deref(),
    )
}

/// Reads the verdict for a user caller. System ABAC decides access; the repository is the System's link.
async fn user_lookup(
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
