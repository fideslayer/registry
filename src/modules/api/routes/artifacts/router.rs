use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};

use crate::modules::api::service::{artifact, create_signed_url, signed_artifact, AppState};

/// Builds every artifact-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/artifacts/{path}", get(artifact))
}

/// Builds the workspace-scoped signed artifact links, mounted under the versioned product API.
pub(crate) fn signed_router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/workspaces/{workspace_id}/artifacts/{artifact}/signed-url",
            post(create_signed_url),
        )
        .route(
            "/workspaces/{workspace_id}/artifacts/{artifact}",
            get(signed_artifact),
        )
}
