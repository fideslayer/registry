use serde_json::{json, Value};
use utoipa::OpenApi;

/// Declares the error body on every operation.
#[path = "document/errors.rs"]
mod errors;
/// Builds generic `OpenAPI` path items.
#[path = "path_items.rs"]
mod path_items;
/// Merges Utoipa-generated endpoint documentation.
#[path = "document/typed_endpoints.rs"]
mod typed_endpoints;

use self::{path_items::openapi_paths, typed_endpoints::merge_typed_endpoint_openapi};
use crate::modules::api::service::TypedEndpointsOpenApi;

/// Returns the `OpenAPI` document for the product API server.
#[must_use]
pub fn openapi_document() -> Value {
    let mut document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": "FidesLayer Product API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "REST API for FidesLayer systems, flows, run_suites, runs, evidence, and reviews."
        },
        "paths": openapi_paths(),
        "components": {
            "schemas": { "JsonObject": { "type": "object", "additionalProperties": true } },
            "securitySchemes": { "bearerAuth": { "type": "http", "scheme": "bearer" } }
        }
    });
    merge_typed_endpoint_openapi(&mut document, TypedEndpointsOpenApi::openapi());
    errors::declare_error_body(&mut document);
    document
}
