use std::sync::Arc;

use axum::{
    routing::{get, post, put},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::modules::api::service::{
    archive_run, artifact, create_flow, create_release_check, create_schedule,
    get_environment_settings, get_evidence, health, list_flows, list_release_checks, list_runs,
    list_schedules, list_system_members, mcp, pause_schedule, remove_system_member,
    resume_schedule, review_run, start_run, stop_run, unarchive_run, update_environment_settings,
    upsert_system_member, AppState,
};

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/flows", get(list_flows).post(create_flow))
        .route(
            "/api/release-checks",
            get(list_release_checks).post(create_release_check),
        )
        .route(
            "/api/settings/environments",
            get(get_environment_settings).put(update_environment_settings),
        )
        .route("/api/schedules", get(list_schedules).post(create_schedule))
        .route("/api/schedules/{schedule_id}/pause", post(pause_schedule))
        .route("/api/schedules/{schedule_id}/resume", post(resume_schedule))
        .route("/api/runs", get(list_runs))
        .route("/api/runs/{flow_id}/start", post(start_run))
        .route("/api/runs/{run_id}/evidence", get(get_evidence))
        .route("/api/runs/{run_id}/stop", post(stop_run))
        .route("/api/runs/{run_id}/review", post(review_run))
        .route("/api/systems/{system_id}/members", get(list_system_members))
        .route(
            "/api/systems/{system_id}/members/{user_id}",
            put(upsert_system_member).delete(remove_system_member),
        )
        .route("/api/runs/{run_id}/archive", post(archive_run))
        .route("/api/runs/{run_id}/unarchive", post(unarchive_run))
        .route("/mcp", post(mcp))
        .route("/artifacts/{*path}", get(artifact))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
