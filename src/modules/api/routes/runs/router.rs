use std::sync::Arc;

use axum::{
    routing::{get, post, put},
    Router,
};

use crate::modules::api::service::{
    archive_run, create_run, create_run_for_flow, delete_run, execute_run, get_evidence, get_run,
    list_runs, review_run, set_run_plan, stop_run, submit_run_result, unarchive_run, update_run,
    AppState,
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
        .route("/runs/{run_id}/review", post(review_run))
        .route("/runs/{run_id}/result", post(submit_run_result))
        .route("/runs/{run_id}/archive", post(archive_run))
        .route("/runs/{run_id}/unarchive", post(unarchive_run))
}
