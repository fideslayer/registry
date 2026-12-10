use sea_query::{Alias, Expr, ExprTrait, Query};

use super::github_app_check_body::PendingCheck;
use super::github_app_checks::linked_target;
use super::routes_web_app_url::verdict_page_link;
use crate::modules::api::{
    query::query_map,
    service::{
        load_flow, load_run,
        systems_service::load_system,
        systems_service::pr_validations::service::{commit_verdict, Lookup},
        systems_service::system_github_repository::load_link,
        ApiError, AppState,
    },
};

/// System, repository, head sha and pull request number of a Run.
type RunGithubContext = (String, String, String, Option<u64>);

/// Reads the System and the GitHub head commit of a Run. `None` when either is missing.
fn github_context(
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

/// Finds the check to publish for a Run. `None` when no verdict or no matching repository link.
pub(crate) fn pending_check(
    state: &AppState,
    run_id: &str,
) -> Result<Option<PendingCheck>, ApiError> {
    let Some((system_id, run_repository_id, head_sha, pr_number)) =
        state.with_db(|db| github_context(db, run_id))?
    else {
        tracing::debug!(run_id, "run has no GitHub context; no check run");
        return Ok(None);
    };
    let Some(link) = load_link(state, &system_id)? else {
        return Ok(None);
    };
    let Some((repository, repository_id)) = linked_target(&link, &run_repository_id) else {
        tracing::warn!(run_id, "run repository is not the linked System repository");
        return Ok(None);
    };
    let verdict = commit_verdict(
        state,
        &system_id,
        &repository,
        &repository_id.to_string(),
        &head_sha,
        None,
        None,
    )?;
    match verdict {
        Lookup::Found(validation) => {
            let run_url = verdict_page_link(
                state,
                &system_id,
                &validation.run_id,
                &repository,
                pr_number,
                &head_sha,
            );
            Ok(Some(PendingCheck {
                repository,
                repository_id,
                head_sha,
                run_url,
                run_id: validation.run_id,
                verdict: validation.status,
                approval: load_system(state, &system_id)?
                    .ok_or(ApiError::NotFound)?
                    .pr_gate_approval,
            }))
        }
        _ => Ok(None),
    }
}
