use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::{build::{build, validate}, facts, store};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::miss_types::{CreateMissReviewRequest, MissReport};
use crate::modules::api::service::{
    normalized_system_id, require_system_action, ApiError, AppState,
};

/// Marks a gap found after an earlier Go. Finds the earlier Runs that missed it, names why, and
/// offers improvements.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/miss-reviews",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    request_body = CreateMissReviewRequest,
    responses(
        (status = 200, description = "The miss report", body = MissReport),
        (status = 400, description = "Invalid description, pull request or commit"),
        (status = 403, description = "No edit access to the System")
    )
)]
pub(crate) async fn create_miss_review(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<CreateMissReviewRequest>,
) -> Result<Json<MissReport>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::EditSystem).await?;
    validate(&request)?;
    let (runs, flows) = facts::load(&state, &system_id)?;
    let report = build(&system_id, request, &runs, &flows);
    store::save(&state, &report)?;
    Ok(Json(report))
}

/// Lists the miss reports of a System, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/miss-reviews",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses((status = 200, description = "Miss reports", body = Vec<MissReport>))
)]
pub(crate) async fn list_miss_reviews(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<MissReport>>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    Ok(Json(store::list(&state, &system_id)?))
}

/// Reads one miss report.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/miss-reviews/{miss_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("miss_id" = String, Path, description = "Miss report identifier")
    ),
    responses(
        (status = 200, description = "The miss report", body = MissReport),
        (status = 404, description = "Report not found")
    )
)]
pub(crate) async fn get_miss_review(
    State(state): State<Arc<AppState>>,
    Path((system_id, miss_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<MissReport>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::ViewSystem).await?;
    Ok(Json(store::load(&state, &system_id, &miss_id)?))
}
