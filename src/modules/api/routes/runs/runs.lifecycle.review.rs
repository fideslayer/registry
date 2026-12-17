use axum::http::HeaderMap;

use super::{empty_to_none, ApiError, AppState, ReviewRequest, Run};
use crate::modules::api::service::ReviewerKind;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run_with_origin;
use crate::modules::api::action_origin::{RecordType, WriteOrigin};
use crate::modules::api::action_origin_store::record_origin;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Authorizes and records a review decision for a run, and returns the review's origin.
pub(crate) async fn review_run(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
    request: ReviewRequest,
) -> Result<(Run, WriteOrigin), ApiError> {
    let (mut stored, origin, subject) =
        load_authorized_run_with_origin(state, headers, &run_id, SystemAction::ViewReport).await?;
    let reviewer = if origin.credential_type == "session" {
        ReviewerKind::Human
    } else {
        ReviewerKind::Agent
    };
    super::runs_plan_gate::require_review(state, &run_id, request.decision, reviewer)?;
    stored.run.record_review_as(request.decision, reviewer);
    stored.run.review_note = empty_to_none(request.note);
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    let reviewed_at = stored.run.reviewed_at.as_deref().unwrap_or_default();
    record_origin(state, RecordType::RunReview, &run_id, &subject, &origin, reviewed_at)?;
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok((stored.run, origin))
}
