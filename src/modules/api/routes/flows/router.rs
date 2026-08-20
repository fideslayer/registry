use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{
    create_flow, create_flow_after_discovery, get_flow, list_flows, update_flow, AppState,
};

/// Builds every Flow-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/flows", get(list_flows).post(create_flow))
        .route(
            "/flows/create-after-discovery",
            axum::routing::post(create_flow_after_discovery),
        )
        .route("/flows/{flow_id}", get(get_flow).put(update_flow))
}
