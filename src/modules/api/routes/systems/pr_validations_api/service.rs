use std::ops::ControlFlow;

use axum::http::HeaderMap;

use super::{
    auth, carry_over,
    head_sha::valid_head_sha,
    linked_system::direct_verdict,
    not_applicable_read::{earlier_not_applicable, not_applicable_for},
    pr_ref::pr_number_from_ref,
    storage, PrValidation, PrValidationQuery,
};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, normalized_system_id, ApiError, AppState,
};

#[path = "../pr_validations_verdict/lookup.rs"]
/// Finds the verdict of one System for one commit.
mod verdict_lookup;
pub(crate) use verdict_lookup::{
    ambiguous_commit, candidate_links, commit_verdict, too_many_repositories,
    MAX_ASKED_REPOSITORIES,
};
use verdict_lookup::user_lookup;

/// Result of one verdict lookup, before HTTP mapping.
pub(crate) enum Lookup {
    /// The worst verdict among the newest Run of each Flow of the System for the commit.
    Found(PrValidation),
    /// The repository that the request named is not linked to the System.
    NotLinked {
        /// GitHub full repository name from the verified token, or the repository id that a user
        /// caller sent. `None` when the request named no repository.
        repository: Option<String>,
    },
    /// The System turned enforcement off: the gate approves without a Run.
    EnforcementOff,
    /// No Run of the System records the commit, but a recorded "not applicable" decision does.
    NotApplicable(String),
    /// No Run of the System records the commit.
    NoRun,
}

/// Verifies the token, then finds the verdict of one System for one commit.
/// `app` is the GitHub App that confirms the PR head for a carried-over approval.
pub(crate) async fn lookup_commit(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    query: &PrValidationQuery,
    app: Option<&GithubAppConfig>,
) -> Result<Lookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let sha = query.sha.as_deref();
    let sha = sha.filter(|value| valid_head_sha(value)).ok_or_else(|| {
        ApiError::BadRequest("sha must be 40 lowercase hexadecimal characters".to_string())
    })?;
    let identity = match auth::verify(state, headers).await {
        Ok(identity) => identity,
        // Not a GitHub Actions token: a user caller reads the linked repository under System ABAC.
        Err(ApiError::Unauthorized) => {
            let repository_id = query.repository_id.as_deref();
            return user_lookup(state, headers, &system_id, sha, repository_id, app).await;
        }
        Err(error) => return Err(error),
    };
    let pr_number = pr_number_from_ref(&identity.git_ref);
    let (repo, repo_id) = (&identity.repository, &identity.repository_id);
    // The linked System is loaded once and serves every step below.
    let system = match direct_verdict(state, &system_id, repo, repo_id, sha)? {
        ControlFlow::Break(found) => return Ok(found),
        ControlFlow::Continue(system) => system,
    };
    // After the Run lookup above, the decision checks run in this order: this commit's "not
    // applicable" decision, then a carried-over approval, then a carried-over "not applicable"
    // decision. The early NoRun exit below comes before the approval.
    if let Some(reason) = not_applicable_for(state, &system, repo_id, pr_number, sha)? {
        return Ok(Lookup::NotApplicable(reason));
    }
    // The GitHub App is asked only when no Run records the requested commit.
    let scope = system.approval_scope;
    // Nothing can carry over without an earlier Run or record. The head is still confirmed below before anything carries over.
    if let Some(number) = pr_number.filter(|_| app.is_some() && !scope.dismisses_stale_approvals())
    {
        if storage::latest_pr_head_sha(state, &system_id, repo_id, number, sha)?.is_none()
            && earlier_not_applicable(state, &system, repo_id, pr_number, sha, Some(sha))?.is_none()
        {
            return Ok(Lookup::NoRun);
        }
    }
    let pr_head = carry_over::confirmed_head(state, app, &identity, pr_number, scope).await?;
    let earlier = carry_over::earlier_approval(
        state,
        &system_id,
        repo_id,
        pr_number,
        sha,
        pr_head.as_deref(),
        &system,
    )?;
    if let Some(validation) = earlier {
        return Ok(Lookup::Found(validation));
    }
    let reason =
        earlier_not_applicable(state, &system, repo_id, pr_number, sha, pr_head.as_deref())?;
    Ok(reason.map_or(Lookup::NoRun, Lookup::NotApplicable))
}

/// Calls `lookup_commit` for a commit without a repository id.
#[cfg(test)]
pub(crate) async fn lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: Option<&str>,
    app: Option<&GithubAppConfig>,
) -> Result<Lookup, ApiError> {
    let query = PrValidationQuery {
        sha: sha.map(str::to_string),
        repository_id: None,
    };
    lookup_commit(state, headers, system_id, &query, app).await
}
