use std::collections::HashSet;

use axum::http::HeaderMap;

use super::{auth, head_sha::valid_head_sha, status, storage, PrValidation};
use crate::modules::api::service::{
    load_flow, normalized_system_id, routes_settings_environment::run_page_link,
    systems_service::system_github_repository::load_link, systems_service::load_system,
    ApiError, AppState,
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
    // Never look a System up by repository id alone: another account may link the same repository.
    // Only the newest Run of each Flow counts; the worst of those verdicts decides.
    let mut seen_flows = HashSet::new();
    let mut worst: Option<PrValidation> = None;
    for stored in storage::runs_for_commit(state, repository_id, sha)? {
        if !seen_flows.insert(stored.run.flow_id.clone()) {
            continue;
        }
        let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id))?;
        if flow.and_then(|flow| flow.system_id).as_deref() != Some(system_id.as_str()) {
            continue;
        }
        let verdict = status::verdict(&stored.run, approval);
        status::log_held(&system_id, &stored.run, approval);
        // Strictly worse only: on a tie the newest Run keeps the answer.
        if worst
            .as_ref()
            .is_none_or(|current| status::severity(verdict) > status::severity(current.status))
        {
            worst = Some(PrValidation {
                status: verdict,
                report_url: run_page_link(&stored.run.id),
                run_id: stored.run.id,
            });
        }
    }
    Ok(worst.map_or(Lookup::NoRun, Lookup::Found))
}
