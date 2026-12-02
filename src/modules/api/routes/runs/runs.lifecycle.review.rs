use axum::http::HeaderMap;

use super::{empty_to_none, now_iso, ApiError, AppState, ReviewRequest, Run};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::ReviewerKind;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

/// Authorizes and records a review decision for a run.
pub(crate) async fn review_run(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
    request: ReviewRequest,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::ViewReport).await?;
    stored.run.review_decision = Some(request.decision);
    // shortcut: Registry cannot tell a user token from an API token (Auth Service returns only allow), so REST reviews record agent. Upgrade when Auth Service returns the principal kind.
    stored.run.reviewer_kind = Some(ReviewerKind::Agent);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok(stored.run)
}
