//! The record of an earlier commit that the gate carries over to the pull request head.
use futures_util::{stream, StreamExt};
use super::super::service::{candidate_links, commit_verdict, Lookup};
use super::NotApplicableViewQuery;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_pull_head::traced_head,
    systems_route::System, ApiError, AppState,
};

/// Most pull request heads that one request reads from GitHub at the same time.
const CONCURRENT_HEAD_READS: usize = 5;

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
    // Without the App nothing carries over, the same as in the gate.
    let Some(app) = app else {
        return Err(ApiError::NotFound);
    };
    let recorded = repositories_with_record(state, &system.id, pr_number)?;
    // GitHub is asked only about a repository that has a record of this pull request and,
    // like in the gate, keeps stale approvals.
    let mut links = candidate_links(state, &system.id, query.repository_id.as_deref())?;
    links.retain(|link| {
        let scope = link.effective_system(system.clone()).approval_scope;
        !scope.dismisses_stale_approvals() && recorded.contains(&link.repository_id)
    });
    let reads: Vec<_> = links
        .iter()
        .map(|link| async move {
            let (name, id) = (&link.repository, &link.repository_id);
            let head = traced_head(&state.client, app, name, id, query.pr_number).await;
            (name, id, head)
        })
        .collect();
    let (mut heads, mut reasons) = (stream::iter(reads).buffered(CONCURRENT_HEAD_READS), Vec::new());
    while let Some((name, id, head)) = heads.next().await {
        let head = match head {
            Ok(head) => head,
            // The App is not on the repository, lacks the permission, or the pull request is
            // gone. A retry does not help, and the gate carries nothing over either.
            Err(failure) if failure.class != "github_error" => continue,
            // The record may well exist, so "not found" would be a wrong answer.
            Err(_) => return Err(ApiError::GithubRead),
        };
        let number = Some(query.pr_number);
        let verdict = commit_verdict(state, &system.id, name, id, sha, number, Some(&head))
            .map_err(stored_data)?;
        if let Lookup::NotApplicable(reason) = verdict {
            reasons.push(reason);
        }
    }
    if reasons.len() > 1 {
        return Err(ApiError::AmbiguousRecords);
    }
    reasons.pop().ok_or(ApiError::NotFound)
}

/// A decode failure here comes from a stored row, never from the request.
fn stored_data(error: ApiError) -> ApiError {
    match error {
        ApiError::Serde(cause) => ApiError::StoredData(cause),
        other => other,
    }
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
