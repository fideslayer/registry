use axum::http::HeaderMap;

use super::{auth, status, storage, PrValidation};
use crate::modules::api::service::{
    load_flow, normalized_system_id, systems_service::system_github_repository::load_link,
    ApiError, AppState,
};

/// Result of one verdict lookup, before HTTP mapping.
pub(super) enum Lookup {
    /// The System's latest Run for the commit.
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
    let linked = load_link(state, &system_id)?;
    if linked.is_none_or(|link| link.repository_id != identity.repository_id) {
        return Ok(Lookup::NotLinked {
            repository: identity.repository,
        });
    }
    // Never look a System up by repository id alone: another account may link the same repository.
    for stored in storage::runs_for_commit(state, &identity.repository_id, sha)? {
        let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id))?;
        if flow.and_then(|flow| flow.system_id).as_deref() == Some(system_id.as_str()) {
            return Ok(Lookup::Found(PrValidation {
                status: status::verdict(&stored.run),
                run_id: stored.run.id,
                report_url: None,
            }));
        }
    }
    Ok(Lookup::NoRun)
}

/// Accepts a 40-character lowercase hexadecimal commit id.
fn valid_head_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
