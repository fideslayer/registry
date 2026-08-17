use axum::http::HeaderMap;

use super::{evidence_bundle, ApiError, AppState, Arc, AxumPath, Evidence, Json, State};

/// Get evidence operation for the product API server.
#[utoipa::path(
    get,
    path = "/api/v1/runs/{run_id}/evidence",
    params(("run_id" = String, Path, description = "Persisted Run identifier")),
    responses((status = 200, description = "Run evidence bundle", body = Evidence))
)]
pub(crate) async fn get_evidence(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Evidence>, ApiError> {
    Ok(Json(evidence_bundle(&state, &headers, &run_id).await?))
}
