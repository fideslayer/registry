use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{health, AppState};

/// Builds every Health-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/health", get(health))
}
