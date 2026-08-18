use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};

use crate::modules::api::service::{
    create_schedule, list_schedules, pause_schedule, resume_schedule, AppState,
};

/// Builds every Schedule-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/schedules", get(list_schedules).post(create_schedule))
        .route("/schedules/{schedule_id}/pause", post(pause_schedule))
        .route("/schedules/{schedule_id}/resume", post(resume_schedule))
}
