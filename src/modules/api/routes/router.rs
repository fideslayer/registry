use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::modules::api::service::{
    archive_run, artifact, create_flow, get_evidence, health, list_flows, list_runs, review_run,
    start_run, stop_run, unarchive_run, AppState,
};

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/flows", get(list_flows).post(create_flow))
        .route("/api/runs", get(list_runs))
        .route("/api/runs/{flow_id}/start", post(start_run))
        .route("/api/runs/{run_id}/evidence", get(get_evidence))
        .route("/api/runs/{run_id}/stop", post(stop_run))
        .route("/api/runs/{run_id}/review", post(review_run))
        .route("/api/runs/{run_id}/archive", post(archive_run))
        .route("/api/runs/{run_id}/unarchive", post(unarchive_run))
        .route("/artifacts/{*path}", get(artifact))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
