//! Repositories that hold a "not applicable" record for one commit of a System, and the reason of a commit for the view.
use std::collections::HashSet;

use super::not_applicable_view::NotApplicableViewQuery;
use super::service::candidate_links;
use crate::modules::api::service::{
    settings_route::validation_store::load_switch, systems_route::System, ApiError, AppState,
};

/// Lists the ids, among `repository_ids`, of the repositories that hold a "not applicable" record
/// of this System for the commit, of any pull request.
pub(super) fn not_applicable_repositories(
    state: &AppState,
    system_id: &str,
    repository_ids: &[String],
    sha: &str,
) -> Result<HashSet<String>, ApiError> {
    state.with_db(|db| {
        let rows = db.query(
            "SELECT repository_id FROM pr_not_applicable_records \
             WHERE repository_id = ANY($1) AND head_sha = $2 AND system_id = $3",
            &[&repository_ids, &sha, &system_id],
        ).map_err(ApiError::read)?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    })
}

/// Reads the one "not applicable" reason of a commit. A record names its repository, so a request
/// without `repository_id` can find it. Two reasons are ambiguous; none is not found.
pub(super) fn commit_reason(
    state: &AppState,
    system: &System,
    query: &NotApplicableViewQuery,
    sha: &str,
) -> Result<String, ApiError> {
    let links = candidate_links(state, &system.id, query.repository_id.as_deref())?;
    // A number that does not fit in i64 cannot match a record.
    let Ok(pr_number) = i64::try_from(query.pr_number) else {
        return Err(ApiError::NotFound);
    };
    let repository_ids: Vec<String> = links.into_iter().map(|link| link.repository_id).collect();
    // One query for all links: a System can link to any number of repositories.
    let mut reasons: Vec<String> = state.with_db(|db| {
        // A record counts only while its workspace still allows not-applicable validation.
        if !load_switch(db, &system.workspace_id)? {
            return Ok(Vec::new());
        }
        let rows = db.query(
            "SELECT reason FROM pr_not_applicable_records \
             WHERE repository_id = ANY($1) AND pr_number = $2 AND head_sha = $3 AND system_id = $4",
            &[&repository_ids, &pr_number, &sha, &system.id],
        ).map_err(ApiError::read)?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    })?;
    if reasons.len() > 1 {
        return Err(ApiError::AmbiguousRecords);
    }
    reasons.pop().ok_or(ApiError::NotFound)
}
