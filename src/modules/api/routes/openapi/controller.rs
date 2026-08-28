#![allow(
    clippy::pub_use,
    reason = "compatibility facade preserves the established OpenAPI module boundary"
)]
use axum::{response::Html, Json};
use serde_json::Value;
/// Builds the product API `OpenAPI` document and merges typed endpoints.
mod document;
/// Defines the documented REST operation contract.
mod operation;
/// Route inventory used to build the product API `OpenAPI` document.
#[path = "operations.rs"]
mod operations;
/// Provides the static Swagger UI HTML shell.
mod swagger_shell;
pub use document::openapi_document;
pub use operation::RestOperation;
/// Returns all mounted REST operations that must appear in `OpenAPI`.
#[must_use]
pub fn documented_rest_operations() -> Vec<RestOperation> {
    operations::documented_rest_operations()
}
/// Serves the `OpenAPI` JSON document.
#[utoipa::path(
    get,
    path = "/api-docs/openapi.json",
    responses((status = 200, description = "Generated OpenAPI document", body = Object))
)]
pub async fn openapi_json() -> Json<Value> {
    Json(openapi_document())
}
/// Serves a Swagger UI page backed by the generated `OpenAPI` document.
#[utoipa::path(
    get,
    path = "/swagger-ui",
    responses((status = 200, description = "Swagger UI HTML", content_type = "text/html"))
)]
pub async fn swagger_ui() -> Html<&'static str> {
    Html(swagger_shell::SWAGGER_UI_HTML)
}
/// Documents the trailing-slash Swagger UI alias served by [`swagger_ui`].
#[expect(dead_code, reason = "Utoipa discovers this documentation-only alias")]
#[utoipa::path(
    get,
    path = "/swagger-ui/",
    responses((status = 200, description = "Swagger UI HTML", content_type = "text/html"))
)]
pub(crate) const fn swagger_ui_trailing_slash_openapi() {}
