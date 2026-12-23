use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};

use crate::modules::api::service::{
    create_run_suite, list_run_suites, start_run_suite_runs, AppState,
};

/// Builds every Run Suite-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/run-suites", get(list_run_suites).post(create_run_suite))
        .route("/run-suites/start", post(start_run_suite_runs))
}
