use std::sync::Arc;

use axum::{routing::get, Router};

use crate::modules::api::{
    routes::openapi::{openapi_json, swagger_ui},
    service::AppState,
};

/// Builds every `OpenAPI` documentation route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/swagger-ui", get(swagger_ui))
        .route("/swagger-ui/", get(swagger_ui))
}
