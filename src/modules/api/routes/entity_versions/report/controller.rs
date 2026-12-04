use axum::{extract::Path, http::HeaderMap};

use super::super::{ApiError, AppState, Arc, EntityVersion, Json, State};
use crate::modules::api::service::entity_versions_service::{
    create_report_version as create_report_version_service,
    list_report_versions as list_report_versions_service,
};

/// Creates an explicit immutable version of the current Report state.
#[utoipa::path(
    post,
    path = "/api/v1/reports/{report_id}/versions",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    responses(
        (status = 200, description = "Created immutable Report version", body = EntityVersion),
        (status = 404, description = "Report not found")
    )
)]
pub(crate) async fn create_report_version(
    State(state): State<Arc<AppState>>,
    Path(report_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<EntityVersion>, ApiError> {
    Ok(Json(
        create_report_version_service(&state, &headers, &report_id).await?,
    ))
}

/// Lists immutable versions created explicitly for one Report.
#[utoipa::path(
    get,
    path = "/api/v1/reports/{report_id}/versions",
    params(("report_id" = String, Path, description = "Persisted Report identifier")),
    responses(
        (status = 200, description = "Immutable Report versions", body = [EntityVersion]),
        (status = 404, description = "Report not found")
    )
)]
pub(crate) async fn list_report_versions(
    State(state): State<Arc<AppState>>,
    Path(report_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<EntityVersion>>, ApiError> {
    Ok(Json(
        list_report_versions_service(&state, &headers, &report_id).await?,
    ))
}
