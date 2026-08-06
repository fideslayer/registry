use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, Method, Request},
    middleware::{from_fn_with_state, Next},
    response::Response,
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

use crate::modules::api::service::{
    archive_run, artifact, authenticated_principal, create_flow, create_schedule,
    create_system_schedule, create_validation, delete_account, get_environment_settings,
    get_evidence, health, list_flows, list_runs, list_schedules, list_system_members,
    list_system_schedules, list_validations, mcp, pause_schedule, remove_system_member,
    resume_schedule, review_run, start_run, start_validation_runs, stop_run, unarchive_run,
    update_environment_settings, upsert_system_member, ApiError, AppState,
};

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    let protected_router = api_version_prefixes()
        .into_iter()
        .fold(Router::new(), |router: Router<Arc<AppState>>, prefix| {
            router.nest(prefix, product_api_routes())
        })
        .route("/artifacts/{*path}", get(artifact))
        .layer(from_fn_with_state(Arc::clone(&state), authenticate_request));

    let cors = cors_layer(&state.settings.cors_allowed_origins);
    Router::new()
        .merge(protected_router)
        .route("/health", get(health))
        .route("/mcp", post(mcp))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Requires a verified Auth0 bearer token before entering protected API routes.
async fn authenticate_request(
    State(state): State<Arc<AppState>>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, ApiError> {
    let principal = authenticated_principal(
        request.headers(),
        &state.client,
        &state.settings.user_management,
    )
    .await?;
    request.extensions_mut().insert(principal);
    Ok(next.run(request).await)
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
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
}

/// Builds reusable product API routes before mounting each supported prefix.
fn product_api_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account", delete(delete_account))
        .route("/flows", get(list_flows).post(create_flow))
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
        .route("/runs", get(list_runs))
        .route("/runs/start", post(start_validation_runs))
        .route("/runs/{flow_id}/start", post(start_run))
        .route("/runs/{run_id}/evidence", get(get_evidence))
        .route("/runs/{run_id}/stop", post(stop_run))
        .route("/runs/{run_id}/review", post(review_run))
        .route("/runs/{run_id}/archive", post(archive_run))
        .route("/runs/{run_id}/unarchive", post(unarchive_run))
}

/// Returns supported product API mount prefixes, oldest to newest.
pub(crate) const fn api_version_prefixes() -> [&'static str; 2] {
    ["/api", "/api/v1"]
}
