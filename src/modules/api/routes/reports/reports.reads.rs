use axum::http::HeaderMap;

use super::{viewable_system_ids, ApiError, AppState, Report};
use crate::modules::api::service::load_reports;

/// Lists active Reports that the principal can view through their owning System.
pub(crate) async fn list_reports(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Vec<Report>, ApiError> {
    let reports = state.with_db(load_reports)?;
    let system_ids = reports.iter().map(|report| report.system_id.as_str());
    let viewable = viewable_system_ids(state, headers, system_ids).await?;
    Ok(reports
        .into_iter()
        .filter(|report| viewable.contains(&report.system_id))
        .collect())
}