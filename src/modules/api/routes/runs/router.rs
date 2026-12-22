use std::sync::Arc;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post, put},
    Router,
};

use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::{
    request::MAX_RUN_ARTIFACT_BODY_BYTES, upload_run_artifact,
};
use crate::modules::api::service::{
    accept_plan_area_flow, archive_run, create_run, create_run_for_flow, delete_run,
    draft_plan_area_flow, execute_run, get_evidence, get_run, list_runs,
    record_plan_area_not_applicable, review_run, set_run_plan, stop_run, submit_run_result,
    unarchive_run, update_run, AppState,
};

/// Builds every Run-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/runs", get(list_runs).post(create_run))
        .route(
            "/runs/{run_id}",
            get(get_run).put(update_run).delete(delete_run),
        )
        .route("/flows/{flow_id}/runs", post(create_run_for_flow))
        .route("/runs/{run_id}/execute", post(execute_run))
        .route("/runs/{run_id}/evidence", get(get_evidence))
        .route("/runs/{run_id}/stop", post(stop_run))
        .route("/runs/{run_id}/plan", put(set_run_plan))
        .route(
            "/runs/{run_id}/plan/areas/{area_id}/flow-draft",
            post(draft_plan_area_flow),
        )
        .route(
            "/runs/{run_id}/plan/areas/{area_id}/accept-flow",
            post(accept_plan_area_flow),
        )
        .route(
            "/runs/{run_id}/plan/areas/{area_id}/not-applicable",
            post(record_plan_area_not_applicable),
        )
        .route("/runs/{run_id}/review", post(review_run))
        .route("/runs/{run_id}/result", post(submit_run_result))
        .route(
            "/runs/{run_id}/artifacts",
            post(upload_run_artifact).layer(DefaultBodyLimit::max(MAX_RUN_ARTIFACT_BODY_BYTES)),
        )
        .route("/runs/{run_id}/archive", post(archive_run))
        .route("/runs/{run_id}/unarchive", post(unarchive_run))
}
