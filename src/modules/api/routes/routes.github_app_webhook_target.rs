use serde_json::Value;

use super::github_app_check_body::{
    check_run_body, enforcement_off_check_body, no_run_check_body, PendingCheck,
};
use super::github_app_check_text::green_not_applicable_body;
use super::github_app_webhook_delivery::PullTarget;
use super::routes_web_app_url::{
    enforcement_off_page_link, not_applicable_page_link, system_runs_page_link, verdict_page_link,
};
use crate::modules::api::service::{
    systems_service::load_system,
    systems_service::pr_validations::service::{commit_verdict, Lookup},
    systems_service::system_github_repository::load_links_by_repository_id,
    ApiError, AppState,
};

/// Returns the only item. The link is not unique per repository, so any other count means no action.
pub(crate) fn single_link<T>(mut links: Vec<T>) -> Option<T> {
    (links.len() == 1).then(|| links.swap_remove(0))
}

/// Builds the repository name, repository id and check body for one commit. `None` means no check.
pub(crate) fn check_body_for(
    state: &AppState,
    target: &PullTarget,
) -> Result<Option<(String, u64, Value)>, ApiError> {
    let links = load_links_by_repository_id(state, &target.repository_id)?;
    let count = links.len();
    // Act only when exactly one System links this repository id. The link is not verified:
    // a second System that links the repository stops the check for the real owner, and a
    // single System that links someone else's repository still gets checks. Tracked in #320.
    let Some(link) = single_link(links) else {
        tracing::warn!(
            repository = %target.repository,
            count,
            "GitHub webhook repository is not linked to exactly one System; no check"
        );
        return Ok(None);
    };
    let Ok(numeric_id) = link.repository_id.parse::<u64>() else {
        tracing::warn!(
            repository_id = %link.repository_id,
            "GitHub webhook link has a repository id that is not numeric; no check"
        );
        return Ok(None);
    };
    // The payload is signed by GitHub, so its head sha is confirmed for a carried-over approval.
    let lookup = commit_verdict(
        state,
        &link.system_id,
        &link.repository,
        &link.repository_id,
        &target.head_sha,
        Some(target.pr_number),
        Some(target.head_sha.as_str()),
    )?;
    let approval = load_system(state, &link.system_id)?
        .ok_or(ApiError::NotFound)?
        .pr_gate_approval;
    let body = match lookup {
        Lookup::EnforcementOff => enforcement_off_check_body(
            &target.head_sha,
            enforcement_off_page_link(
                state,
                &link.system_id,
                &link.repository,
                target.pr_number,
                &target.head_sha,
            )
            .as_deref(),
        ),
        Lookup::Found(validation) => check_run_body(&PendingCheck {
            repository: link.repository.clone(),
            repository_id: numeric_id,
            head_sha: target.head_sha.clone(),
            run_url: verdict_page_link(
                state,
                &link.system_id,
                &validation.run_id,
                &link.repository,
                Some(target.pr_number),
                &target.head_sha,
            ),
            run_id: validation.run_id,
            verdict: validation.status,
            approval,
        }),
        Lookup::NotApplicable(reason) => green_not_applicable_body(
            &target.head_sha,
            &reason,
            not_applicable_page_link(
                state,
                &link.system_id,
                &link.repository,
                Some(target.pr_number),
                &target.head_sha,
            )
            .as_deref(),
        ),
        Lookup::NoRun => no_run_check_body(
            &link.repository,
            &target.head_sha,
            approval,
            system_runs_page_link(state, &link.system_id).as_deref(),
        ),
        Lookup::NotLinked { repository } => {
            tracing::warn!(%repository, "GitHub webhook repository is not linked to the System; no check");
            return Ok(None);
        }
    };
    Ok(Some((link.repository, numeric_id, body)))
}

#[cfg(test)]
#[path = "routes.github_app_webhook_target_tests.rs"]
mod tests;
