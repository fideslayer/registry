use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{
    create_report, create_report_version, delete_report, get_report, list_report_versions,
    list_reports, update_report, AppState,
};

/// Builds every Report-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/reports", get(list_reports).post(create_report))
        .route(
            "/reports/{report_id}",
            get(get_report).put(update_report).delete(delete_report),
        )
        .route(
            "/reports/{report_id}/versions",
            get(list_report_versions).post(create_report_version),
        )
}
