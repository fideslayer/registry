use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::{
    query::execute,
    service::{ApiError, RunGithubContext},
};

/// Converts the pull request number for storage, rejecting values out of range.
pub(super) fn github_pr_number(github: &RunGithubContext) -> Result<i64, ApiError> {
    i64::try_from(github.pr_number).map_err(|error| {
        ApiError::BadRequest(format!("github.pr_number is out of range: {error}"))
    })
}

/// Records GitHub pull request context on a freshly saved Run's lookup columns.
pub(super) fn save_github_context(
    db: &mut postgres::Client,
    run_id: &str,
    github: &RunGithubContext,
    pr_number: i64,
) -> Result<(), ApiError> {
    let update = Query::update()
        .table(Alias::new("runs"))
        .values([
            (
                Alias::new("github_repository_id"),
                Expr::value(github.repository_id.clone()),
            ),
            (
                Alias::new("github_repository"),
                Expr::value(github.repository.clone()),
            ),
            (Alias::new("github_pr_number"), Expr::value(pr_number)),
            (
                Alias::new("github_head_sha"),
                Expr::value(github.head_sha.clone()),
            ),
            (
                Alias::new("github_pr_title"),
                Expr::value(github.pr_title.clone()),
            ),
        ])
        .and_where(Expr::col(Alias::new("id")).eq(run_id))
        .to_owned();
    execute(db, update).map(|_| ())
}
