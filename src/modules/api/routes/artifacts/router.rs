use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::service::{artifact, AppState};

/// Builds every artifact-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/artifacts/{path}", get(artifact))
}
