use std::sync::Arc;

use axum::{
    routing::{get, put},
    Router,
};

use crate::modules::api::service::{
    create_system, create_system_schedule, delete_system, get_system, list_system_members,
    list_system_schedules, list_systems, remove_system_member, update_system, upsert_system_member,
    AppState,
};

/// Builds every System-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/systems", get(list_systems).post(create_system))
        .route(
            "/systems/{system_id}",
            get(get_system).put(update_system).delete(delete_system),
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
}
