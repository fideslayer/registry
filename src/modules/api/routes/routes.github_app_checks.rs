use sea_query::{Alias, Expr, ExprTrait, Query};

use super::github_app_auth::github_app_config;
use super::github_app_check_body::PendingCheck;
use super::github_app_http::post_check_run;
use crate::modules::api::{
    query::query_map,
    service::{
        load_flow, load_run,
        systems_service::pr_validations::service::{commit_verdict, Lookup},
        ApiError, AppState,
    },
};

/// Reads the GitHub context of a Run and the System of its Flow. `None` when either is missing.
fn github_context(
    db: &mut postgres::Client,
    run_id: &str,
) -> Result<Option<(String, String, String, String)>, ApiError> {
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
            Alias::new("github_repository"),
            Alias::new("github_head_sha"),
        ])
        .from(Alias::new("runs"))
        .and_where(Expr::col(Alias::new("id")).eq(run_id))
        .and_where(Expr::col(Alias::new("deleted_at")).is_null())
        .to_owned();
    let rows = query_map(db, select, |row| {
        Ok((
            row.try_get::<_, Option<String>>(0)?,
            row.try_get::<_, Option<String>>(1)?,
            row.try_get::<_, Option<String>>(2)?,
        ))
    })?;
    Ok(match rows.into_iter().next() {
        Some((Some(repository_id), Some(repository), Some(head_sha))) => {
            Some((system_id, repository_id, repository, head_sha))
        }
        _ => None,
    })
}

/// Finds the check to publish for a Run. `None` when the Run has no GitHub context or no verdict.
fn pending_check(state: &AppState, run_id: &str) -> Result<Option<PendingCheck>, ApiError> {
    let Some((system_id, repository_id, repository, head_sha)) =
        state.with_db(|db| github_context(db, run_id))?
    else {
        return Ok(None);
    };
    match commit_verdict(state, &system_id, &repository, &repository_id, &head_sha)? {
        Lookup::Found(validation) => Ok(Some(PendingCheck {
            repository,
            head_sha,
            run_id: validation.run_id,
            verdict: validation.status,
        })),
        _ => Ok(None),
    }
}

/// Publishes the `validation` check run for a Run as the `FidesLayer` App.
///
/// Does nothing unless the App settings are present. The GitHub call runs in a background
/// task, so a GitHub failure never fails or slows the caller.
pub(crate) fn publish_pr_check(state: &AppState, run_id: &str) {
    let Some(app) = github_app_config() else {
        return;
    };
    let check = match pending_check(state, run_id) {
        Ok(Some(check)) => check,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(%error, run_id, "GitHub App check lookup failed");
            return;
        }
    };
    let client = state.client.clone();
    tokio::spawn(async move {
        if let Err(error) = post_check_run(&client, app, &check).await {
            tracing::warn!(%error, run_id = %check.run_id, "GitHub App check run publish failed");
        }
    });
}
