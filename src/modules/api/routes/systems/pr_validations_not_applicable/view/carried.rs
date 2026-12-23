//! The record of an earlier commit that the gate carries over to the pull request head.
use super::super::service::{candidate_links, commit_verdict, Lookup};
use super::NotApplicableViewQuery;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_pull_head::pull_request_head,
    systems_route::System, ApiError, AppState,
};

/// Reads the carried-over reason of a commit that has no record of its own. It asks the gate,
/// so the view follows the same rules as the `validation` check. Two reasons are ambiguous.
pub(super) async fn carried_reason(
    state: &AppState,
    system: &System,
    query: &NotApplicableViewQuery,
    sha: &str,
    app: Option<&GithubAppConfig>,
) -> Result<String, ApiError> {
    // A number that does not fit in i64 cannot match a record.
    let Ok(pr_number) = i64::try_from(query.pr_number) else {
        return Err(ApiError::NotFound);
    };
    let recorded = repositories_with_record(state, &system.id, pr_number)?;
    let mut reasons = Vec::new();
    for link in candidate_links(state, &system.id, query.repository_id.as_deref())? {
        // Only a repository with a record of this pull request can carry one, so GitHub
        // is asked about no other repository.
        if !recorded.contains(&link.repository_id) {
            continue;
        }
        let (name, id) = (&link.repository, &link.repository_id);
        let head = pull_request_head(&state.client, app, name, id, query.pr_number).await;
        let number = Some(query.pr_number);
        let verdict = commit_verdict(state, &system.id, name, id, sha, number, head.as_deref())?;
        if let Lookup::NotApplicable(reason) = verdict {
            reasons.push(reason);
        }
    }
    if reasons.len() > 1 {
        return Err(ApiError::AmbiguousRecords);
    }
    reasons.pop().ok_or(ApiError::NotFound)
}

/// Lists the ids of the repositories that have a record of any commit of the pull request.
fn repositories_with_record(
    state: &AppState,
    system_id: &str,
    pr_number: i64,
) -> Result<Vec<String>, ApiError> {
    state.with_db(|db| {
        let rows = db.query(
            "SELECT DISTINCT repository_id FROM pr_not_applicable_records \
             WHERE pr_number = $1 AND system_id = $2",
            &[&pr_number, &system_id],
        ).map_err(ApiError::read)?;
        Ok(rows.iter().map(|row| row.get::<_, String>(0)).collect())
    })
}
