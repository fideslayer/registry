use axum::{response::Html, Json};
use serde_json::{json, Map, Value};
use utoipa::OpenApi;

use crate::modules::api::service::TypedEndpointsOpenApi;

/// Route inventory used to build the product API `OpenAPI` document.
#[path = "../operations.rs"]
mod operations;

/// REST operation documented in the product `OpenAPI` schema.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestOperation {
    /// Lowercase HTTP method used by `OpenAPI` path items.
    pub method: &'static str,
    /// Absolute HTTP path exposed by the product API router.
    pub path: String,
    /// Human-readable operation summary.
    pub summary: &'static str,
    /// Swagger tag grouping for the operation.
    pub tag: &'static str,
}

/// Returns the `OpenAPI` document for the product API server.
#[must_use]
pub fn openapi_document() -> Value {
    let mut document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": "FidesLayer Product API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "REST API for FidesLayer systems, flows, validations, runs, evidence, and reviews."
        },
        "paths": openapi_paths(),
        "components": {
            "schemas": {
                "JsonObject": {
                    "type": "object",
                    "additionalProperties": true
                }
            }
        }
    });
    merge_typed_endpoint_openapi(&mut document);
    document
}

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
    Html(SWAGGER_UI_HTML)
}

/// Documents the trailing-slash Swagger UI alias served by [`swagger_ui`].
#[expect(dead_code, reason = "Utoipa discovers this documentation-only alias")]
#[utoipa::path(
    get,
    path = "/swagger-ui/",
    responses((status = 200, description = "Swagger UI HTML", content_type = "text/html"))
)]
pub(crate) const fn swagger_ui_trailing_slash_openapi() {}

/// Builds the `paths` object for every documented REST operation.
fn openapi_paths() -> Value {
    let mut paths = Map::new();
    for operation in documented_rest_operations() {
        let entry = paths
            .entry(operation.path.clone())
            .or_insert_with(|| json!({}));
        let path_item = entry
            .as_object_mut()
            .expect("OpenAPI path item should be an object");
        path_item.insert(operation.method.to_string(), operation_document(&operation));
    }
    Value::Object(paths)
}
