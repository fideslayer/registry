use serde_json::{json, Value};

use super::super::super::RestOperation;

/// Builds one operation object for a Swagger path item.
pub(super) fn operation_document(operation: &RestOperation) -> Value {
    let mut document = json!({
        "tags": [operation.tag], "summary": operation.summary,
        "operationId": operation_id(operation.method, &operation.path),
        "responses": { "200": { "description": "Successful response" }, "default": { "description": "Error response" } }
    });
    if let Some(parameters) = path_parameters(&operation.path) {
        document["parameters"] = parameters;
    }
    if matches!(operation.method, "post" | "put" | "patch") {
        document["requestBody"] = json!({ "required": false, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/JsonObject" } } } });
    }
    document
}

/// Extracts Swagger path parameters from an absolute route path.
fn path_parameters(path: &str) -> Option<Value> {
    let parameters = path
        .split('/')
        .filter_map(|segment| segment.strip_prefix('{').and_then(|value| value.strip_suffix('}')))
        .map(|name| json!({ "name": name, "in": "path", "required": true, "schema": { "type": "string" } }))
        .collect::<Vec<_>>();
    (!parameters.is_empty()).then_some(Value::Array(parameters))
}

/// Builds a stable operation id from a route method and path.
fn operation_id(method: &str, path: &str) -> String {
    let suffix = path
        .trim_matches('/')
        .replace(['{', '}'], "")
        .replace(['/', '-'], "_");
    format!("{method}_{suffix}")
}
