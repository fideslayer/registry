use axum::{extract::Path, http::HeaderMap};

use super::super::{ApiError, AppState, Arc, EntityVersion, Json, State};
use crate::modules::api::service::entity_versions_service::{
    create_flow_version as create_flow_version_service,
    list_flow_versions as list_flow_versions_service,
};

/// Creates an explicit immutable version of the current Flow state.
#[utoipa::path(
    post,
    path = "/api/v1/flows/{flow_id}/versions",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 200, description = "Created immutable Flow version", body = EntityVersion),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn create_flow_version(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<EntityVersion>, ApiError> {
    Ok(Json(
        create_flow_version_service(&state, &headers, &flow_id).await?,
    ))
}

/// Lists immutable versions created explicitly for one Flow.
#[utoipa::path(
    get,
    path = "/api/v1/flows/{flow_id}/versions",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 200, description = "Immutable Flow versions", body = [EntityVersion]),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn list_flow_versions(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<EntityVersion>>, ApiError> {
    Ok(Json(
        list_flow_versions_service(&state, &headers, &flow_id).await?,
    ))
}
