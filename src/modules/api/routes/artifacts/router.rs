use std::sync::Arc;

use axum::{
    http::{
        header::{CACHE_CONTROL, REFERRER_POLICY},
        HeaderValue,
    },
    routing::{get, post},
    Router,
};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::modules::api::service::{artifact, create_signed_url, signed_artifact, AppState};

/// Builds every artifact-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/artifacts/{path}", get(artifact))
}

/// Builds the workspace-scoped signed artifact links, mounted under the versioned product API.
///
/// A signed link is a credential, so every response carries `Cache-Control: no-store` and
/// `Referrer-Policy: no-referrer`, which keeps the link out of caches and outgoing `Referer` headers.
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
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
}
