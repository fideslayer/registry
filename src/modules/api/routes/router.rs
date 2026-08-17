use std::sync::Arc;

use axum::{
    http::{header, HeaderValue, Method},
    routing::{get, patch, post, put},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::modules::api::service::{
    archive_run, archive_workspace, artifact, create_flow, create_report, create_run,
    create_schedule, create_system, create_system_schedule, create_validation, create_workspace,
    create_workspace_membership, delete_report, delete_run, delete_system,
    delete_workspace_membership, execute_run, export_workspace, get_environment_settings,
    get_evidence, get_flow, get_report, get_run, get_system, get_token_attribute_profile,
    get_workspace, health, import_workspace, list_flows, list_reports, list_runs, list_schedules,
    list_system_members, list_system_schedules, list_systems, list_validations,
    list_workspace_memberships, list_workspaces, mcp, pause_schedule, put_token_attribute_profile,
    remove_system_member, resume_schedule, review_run, start_run, start_validation_runs, stop_run,
    unarchive_run, update_environment_settings, update_flow, update_report, update_run,
    update_system, update_workspace, update_workspace_membership, upsert_system_member, AppState,
};

use super::openapi::{openapi_json, swagger_ui};

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    let product_router = Router::new().nest("/api/v1", product_api_routes());

    let cors = cors_layer(&state.settings.cors_allowed_origins);
    product_router
        .route("/health", get(health))
        .route("/mcp", post(mcp))
        .route("/artifacts/{*path}", get(artifact))
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/swagger-ui", get(swagger_ui))
        .route("/swagger-ui/", get(swagger_ui))
        .layer(cors)
        .layer(TraceLayer::new_for_http().make_span_with(crate::telemetry::request_span))
        .with_state(state)
}

/// Builds a restrictive CORS layer from configured browser origins.
fn cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let origins = allowed_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect::<Vec<_>>();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(allowed_request_headers())
}

/// Returns the browser request headers allowed by the protected API CORS policy.
pub(crate) const fn allowed_request_headers() -> [header::HeaderName; 3] {
    [
        header::AUTHORIZATION,
        header::CONTENT_TYPE,
        header::HeaderName::from_static("traceparent"),
    ]
}

/// Builds the canonical versioned product API routes.
fn product_api_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/workspaces/{workspace_id}",
            get(get_workspace).patch(update_workspace),
        )
        .route("/workspaces/{workspace_id}/export", get(export_workspace))
        .route("/workspaces/{workspace_id}/import", post(import_workspace))
        .route(
            "/workspaces/{workspace_id}/archive",
            post(archive_workspace),
        )
        .route(
            "/workspaces/{workspace_id}/memberships",
            get(list_workspace_memberships).post(create_workspace_membership),
        )
        .route(
            "/workspaces/{workspace_id}/memberships/{user_id}",
            patch(update_workspace_membership).delete(delete_workspace_membership),
        )
        .route("/systems", get(list_systems).post(create_system))
        .route(
            "/systems/{system_id}",
            get(get_system).put(update_system).delete(delete_system),
        )
        .route("/flows", get(list_flows).post(create_flow))
        .route("/reports", get(list_reports).post(create_report))
        .route(
            "/reports/{report_id}",
            get(get_report).put(update_report).delete(delete_report),
        )
        .route("/flows/{flow_id}", get(get_flow).put(update_flow))
        .route(
            "/release-checks",
            get(list_validations).post(create_validation),
        )
        .route(
            "/validations",
            get(list_validations).post(create_validation),
        )
        .route("/validations/start", post(start_validation_runs))
        .route(
            "/settings/environments",
            get(get_environment_settings).put(update_environment_settings),
        )
        .route(
            "/token-attribute-profile",
            get(get_token_attribute_profile).put(put_token_attribute_profile),
        )
        .route("/systems/{system_id}/members", get(list_system_members))
        .route(
            "/systems/{system_id}/schedules",
            get(list_system_schedules).post(create_system_schedule),
        )
        .route(
            "/systems/{system_id}/members/{user_id}",
            put(upsert_system_member).delete(remove_system_member),
        )
        .route("/schedules", get(list_schedules).post(create_schedule))
        .route("/schedules/{schedule_id}/pause", post(pause_schedule))
        .route("/schedules/{schedule_id}/resume", post(resume_schedule))
        .route("/runs", get(list_runs).post(create_run))
        .route(
            "/runs/{run_id}",
            get(get_run).put(update_run).delete(delete_run),
        )
        .route("/runs/start", post(start_validation_runs))
        .route("/runs/{flow_id}/start", post(start_run))
        .route("/runs/{run_id}/execute", post(execute_run))
        .route("/runs/{run_id}/evidence", get(get_evidence))
        .route("/runs/{run_id}/stop", post(stop_run))
        .route("/runs/{run_id}/review", post(review_run))
        .route("/runs/{run_id}/archive", post(archive_run))
        .route("/runs/{run_id}/unarchive", post(unarchive_run))
}
