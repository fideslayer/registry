use serde_json::Value;

use super::github_app_check_body::{
    check_run_body, enforcement_off_check_body, no_run_check_body, PendingCheck,
};
use super::github_app_check_text::green_not_applicable_body;
use super::github_app_webhook_delivery::PullTarget;
use super::routes_github_app_run_context::run_progress;
use super::routes_web_app_url::{
    enforcement_off_page_link, no_run_page_link, not_applicable_page_link, verdict_page_link,
};
use crate::modules::api::service::{
    systems_service::load_system, systems_service::pr_validations::service::Lookup,
    systems_service::system_github_repository::SystemGithubRepository, ApiError, AppState,
};

/// Builds the check body for the lookup of one commit. `None` when the repository is not linked.
pub(super) fn lookup_check_body(
    state: &AppState,
    link: &SystemGithubRepository,
    numeric_id: u64,
    target: &PullTarget,
    lookup: Lookup,
) -> Result<Option<Value>, ApiError> {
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
        Lookup::Found(validation) => {
            // The page shows the tested commit: a carried-over approval links to the earlier one.
            let tested_sha = validation
                .pull_request
                .as_ref()
                .map_or(target.head_sha.as_str(), |pull| pull.head_sha.as_str());
            check_run_body(&PendingCheck {
                repository: link.repository.clone(),
                repository_id: numeric_id,
                head_sha: target.head_sha.clone(),
                run_url: verdict_page_link(
                    state,
                    &link.system_id,
                    &validation.run_id,
                    &link.repository,
                    Some(target.pr_number),
                    tested_sha,
                ),
                progress: state.with_db(|db| {
                    run_progress(db, &validation.run_id, validation.coverage_complete.is_some())
                })?,
                run_id: validation.run_id,
                verdict: validation.status,
                approval,
            })
        }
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
            no_run_page_link(
                state,
                &link.system_id,
                &link.repository,
                Some(target.pr_number),
                &target.head_sha,
            )
            .as_deref(),
        ),
        Lookup::NotLinked { repository } => {
            tracing::error!(%repository, "GitHub webhook repository is not linked to the System; no check");
            return Ok(None);
        }
    };
    Ok(Some(body))
}
