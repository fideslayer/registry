use super::github_app_check_body::PendingCheck;
use super::github_app_checks::linked_target;
use super::routes_github_app_run_context::{github_context, run_progress};
use super::routes_web_app_url::verdict_page_link;
use crate::modules::api::service::{
    systems_service::load_system,
    systems_service::pr_validations::service::{commit_verdict, Lookup},
    systems_service::system_github_repository::load_link_for_repository,
    ApiError, AppState,
};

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
    let link = load_link_for_repository(state, &system_id, &run_repository_id)?;
    let target = link.and_then(|link| linked_target(&link, &run_repository_id));
    let Some((repository, repository_id)) = target else {
        tracing::warn!(run_id, "run repository is not linked to the System");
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
            // Coverage is set when any Run of the commit has a saved plan.
            let planned = validation.coverage_complete.is_some();
            let progress = state.with_db(|db| run_progress(db, &validation.run_id, planned))?;
            Ok(Some(PendingCheck {
                progress,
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
