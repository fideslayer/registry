use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::{
    query::query_map,
    service::{ApiError, AppState},
};

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// Pull request that the Run behind a gate verdict recorded.
pub(crate) struct PullRequest {
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
    /// Pull request number.
    pub(crate) number: u64,
    /// Pull request title. Null when the caller that created the Run sent none.
    pub(crate) title: Option<String>,
    /// Full head commit id the Run validated.
    pub(crate) head_sha: String,
    /// Pull request page on GitHub.
    pub(crate) url: String,
}

/// Reads the pull request a Run recorded. `None` when the Run has no GitHub pull request context.
pub(super) fn of_run(state: &AppState, run_id: &str) -> Result<Option<PullRequest>, ApiError> {
    let select = Query::select()
        .columns([
            Alias::new("github_repository"),
            Alias::new("github_head_sha"),
            Alias::new("github_pr_title"),
        ])
        .column(Alias::new("github_pr_number"))
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("id")).eq(run_id))
        .to_owned();
    let rows = state.with_db(|db| {
        query_map(db, select, |row| {
            Ok((
                row.try_get::<_, Option<String>>(0)?,
                row.try_get::<_, Option<String>>(1)?,
                row.try_get::<_, Option<String>>(2)?,
                row.try_get::<_, Option<i64>>(3)?,
            ))
        })
    })?;
    Ok(match rows.into_iter().next() {
        Some((Some(repository), Some(head_sha), title, Some(number))) => {
            u64::try_from(number).ok().map(|number| PullRequest {
                url: format!("https://github.com/{repository}/pull/{number}"),
                repository,
                number,
                title,
                head_sha,
            })
        }
        _ => None,
    })
}
