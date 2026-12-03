use axum::http::HeaderMap;

use super::{
    auth, carry_over, commit::verdict_for_commit, head_sha::valid_head_sha,
    pr_ref::pr_number_from_ref, PrValidation,
};
use crate::modules::api::service::{
    normalized_system_id, systems_service::load_system,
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
    /// No Run of the System records the commit.
    NoRun,
}

/// Verifies the token, then finds the verdict of one System for one commit.
pub(super) async fn lookup(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    sha: Option<&str>,
) -> Result<Lookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let sha = sha.filter(|value| valid_head_sha(value)).ok_or_else(|| {
        ApiError::BadRequest("sha must be 40 lowercase hexadecimal characters".to_string())
    })?;
    let identity = auth::verify(state, headers).await?;
    commit_verdict(
        state,
        &system_id,
        &identity.repository,
        &identity.repository_id,
        sha,
        pr_number_from_ref(&identity.git_ref),
    )
}

/// Finds the verdict of one System for one commit. Callers pass a repository id that a
/// verified token proved, never one taken from the request.
pub(crate) fn commit_verdict(
    state: &AppState,
    system_id: &str,
    repository: &str,
    repository_id: &str,
    sha: &str,
    // PR number proven by the verified token
    pr_number: Option<u64>,
) -> Result<Lookup, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let linked = load_link(state, &system_id)?;
    if linked.is_none_or(|link| link.repository_id != repository_id) {
        return Ok(Lookup::NotLinked {
            repository: repository.to_string(),
        });
    }
    let approval = load_system(state, &system_id)?
        .ok_or(ApiError::NotFound)?
        .pr_gate_approval;
    if let Some(validation) = verdict_for_commit(state, &system_id, repository_id, sha, approval)? {
        return Ok(Lookup::Found(validation));
    }
    let earlier =
        carry_over::earlier_approval(state, &system_id, repository_id, pr_number, sha, approval)?;
    Ok(earlier.map_or(Lookup::NoRun, Lookup::Found))
}
