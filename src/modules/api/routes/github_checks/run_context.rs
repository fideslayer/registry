use sea_query::{Alias, Expr, ExprTrait, Query};

use crate::modules::api::{
    query::query_map,
    service::{load_flow, load_run, ApiError, RunStatus},
};

/// System, repository, head sha and pull request number of a Run.
pub(super) type RunGithubContext = (String, String, String, Option<u64>);

/// Reads the System and the GitHub head commit of a Run. `None` when either is missing.
pub(super) fn github_context(
    db: &mut postgres::Client,
    run_id: &str,
) -> Result<Option<RunGithubContext>, ApiError> {
    let Some(stored) = load_run(db, run_id)? else {
        return Ok(None);
    };
    let Some(system_id) = load_flow(db, &stored.run.flow_id)?.and_then(|flow| flow.system_id)
    else {
        return Ok(None);
    };
    let select = Query::select()
        .columns([
            Alias::new("github_repository_id"),
            Alias::new("github_head_sha"),
            Alias::new("github_pr_number"),
        ])
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("id")).eq(run_id))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned();
    let rows = query_map(db, select, |row| {
        Ok((
            row.try_get::<_, Option<String>>(0)?,
            row.try_get::<_, Option<String>>(1)?,
            row.try_get::<_, Option<i64>>(2)?,
        ))
    })?;
    Ok(match rows.into_iter().next() {
        Some((Some(repository_id), Some(head_sha), pr_number)) => Some((
            system_id,
            repository_id,
            head_sha,
            pr_number.and_then(|number| u64::try_from(number).ok()),
        )),
        _ => None,
    })
}

/// Word for an open Run with no result: `planning` until the commit has a plan, then `running`.
pub(crate) fn run_progress(
    db: &mut postgres::Client,
    run_id: &str,
    planned: bool,
) -> Result<Option<&'static str>, ApiError> {
    // A runtime-manager Run can finish without steps, so the status counts too.
    let open = load_run(db, run_id)?.is_some_and(|stored| {
        stored.run.steps.is_none()
            && matches!(
                stored.run.status,
                RunStatus::Ready | RunStatus::Initializing | RunStatus::Running
            )
    });
    Ok(open.then_some(if planned { "running" } else { "planning" }))
}
