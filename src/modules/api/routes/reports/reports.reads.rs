use axum::http::HeaderMap;

use super::{can_view_system, ApiError, AppState, Report};
use crate::modules::api::service::load_reports;

/// Lists active Reports that the principal can view through their owning System.
pub(crate) async fn list_reports(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Report>, ApiError> {
    let reports = state.with_db(load_reports)?;
    let mut visible = Vec::new();
    for report in reports {
        if can_view_system(state, headers, &report.system_id).await? {
            visible.push(report);
        }
    }
    Ok(visible)
}