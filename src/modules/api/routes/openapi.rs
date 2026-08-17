use axum::{response::Html, Json};
use serde_json::{json, Map, Value};
use utoipa::OpenApi;

use crate::modules::api::service::TypedEndpointsOpenApi;

/// Route inventory used to build the product API `OpenAPI` document.
#[path = "openapi.operations.rs"]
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
            "description": "REST API for FidesLayer systems, flows, validations, runs, schedules, evidence, and reviews."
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
pub(crate) fn swagger_ui_trailing_slash_openapi() {}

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

/// Builds one operation object for a Swagger path item.
fn operation_document(operation: &RestOperation) -> Value {
    let mut document = json!({
        "tags": [operation.tag],
        "summary": operation.summary,
        "operationId": operation_id(operation.method, &operation.path),
        "responses": {
            "200": { "description": "Successful response" },
            "default": { "description": "Error response" }
        }
    });

    if let Some(parameters) = path_parameters(&operation.path) {
        document["parameters"] = parameters;
    }
    if matches!(operation.method, "post" | "put" | "patch") {
        document["requestBody"] = json!({
            "required": false,
            "content": {
                "application/json": {
                    "schema": { "$ref": "#/components/schemas/JsonObject" }
                }
            }
        });
    }
    document
}

/// Merges every endpoint registered in the typed Utoipa aggregate.
fn merge_typed_endpoint_openapi(document: &mut Value) {
    let typed = serde_json::to_value(TypedEndpointsOpenApi::openapi())
        .expect("Utoipa typed endpoint document should serialize");
    let paths = typed["paths"]
        .as_object()
        .expect("Utoipa typed endpoint paths should be an object");
    let target_paths = document["paths"]
        .as_object_mut()
        .expect("OpenAPI paths should be an object");
    target_paths.extend(paths.clone());
    let schemas = typed["components"]["schemas"]
        .as_object()
        .expect("Utoipa typed endpoint schemas should be an object");
    let target_schemas = document["components"]["schemas"]
        .as_object_mut()
        .expect("OpenAPI schemas should be an object");
    target_schemas.extend(schemas.clone());
}

/// Extracts Swagger path parameters from an absolute route path.
fn path_parameters(path: &str) -> Option<Value> {
    let parameters = path
        .split('/')
        .filter_map(|segment| {
            segment
                .strip_prefix('{')
                .and_then(|value| value.strip_suffix('}'))
        })
        .map(|name| {
            json!({
                "name": name,
                "in": "path",
                "required": true,
                "schema": { "type": "string" }
            })
        })
        .collect::<Vec<_>>();

    if parameters.is_empty() {
        None
    } else {
        Some(Value::Array(parameters))
    }
}

/// Builds a stable operation id from a route method and path.
fn operation_id(method: &str, path: &str) -> String {
    let suffix = path
        .trim_matches('/')
        .replace(['{', '}'], "")
        .replace(['/', '-'], "_");
    format!("{method}_{suffix}")
}

/// Minimal Swagger UI shell served by the product API.
const SWAGGER_UI_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>FidesLayer API Swagger UI</title>
  <style>@import url("https://unpkg.com/swagger-ui-dist@5/swagger-ui.css");</style>
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>window.onload = () => SwaggerUIBundle({ url: '/api-docs/openapi.json', dom_id: '#swagger-ui' });</script>
</body>
</html>"#;
