use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, Json, Run, State};
use crate::modules::api::service::runs_list_service::list_visible_runs;

/// List runs operation for the product API server.
#[utoipa::path(
    get,
    path = "/api/v1/runs",
    responses((status = 200, description = "Visible runs", body = [Run]))
)]
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Run>>, ApiError> {
    Ok(Json(list_visible_runs(&state, &headers).await?))
}
