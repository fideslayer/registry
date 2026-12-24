//! The record of an earlier commit that the gate carries over to the pull request head.
use super::super::service::{candidate_links, commit_verdict, Lookup};
use super::NotApplicableViewQuery;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_head_failure::FailureClass,
    github_app_pull_head::traced_head,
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
    // Without the App nothing carries over, the same as in the gate.
    let Some(app) = app else {
        return Err(ApiError::NotFound);
    };
    let recorded = repositories_with_record(state, &system.id, pr_number)?;
    let links: Vec<_> = candidate_links(state, &system.id, query.repository_id.as_deref())?
        .into_iter()
        .filter(|link| {
            // Only a repository with a record of this pull request can carry one, so GitHub
            // is asked about no other repository.
            // Like the gate, GitHub is not asked when the repository dismisses stale approvals.
            let scope = link.effective_system(system.clone()).approval_scope;
            recorded.contains(&link.repository_id) && !scope.dismisses_stale_approvals()
        })
        .collect();
    // Lookups run at once, so load time does not grow with the repository count.
    let heads = futures_util::future::join_all(links.iter().map(|link| {
        traced_head(&state.client, app, &link.repository, &link.repository_id, query.pr_number)
    }))
    .await;
    let mut reasons = Vec::new();
    for (link, head) in links.iter().zip(heads) {
        let (name, id) = (&link.repository, &link.repository_id);
        let head = match head {
            Ok(head) => head,
            Err(failure) => match failure.class {
                // The App is not on the repository, or the pull request is gone. A retry does not
                // help, and the gate carries nothing over either.
                FailureClass::NotFound => continue,
                // A refused permission or a GitHub failure leaves the record unknown, so "not found"
                // would be a wrong answer. Our own setup fault is also an error. None of them is "not found".
                FailureClass::PermissionMissing
                | FailureClass::GithubError
                | FailureClass::Configuration
                | FailureClass::RepositoryIdNotANumber => {
                    return Err(ApiError::head_failure(
                        &failure,
                        name,
                        format!("pull request {}", query.pr_number),
                        true,
                    ))
                }
            },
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
