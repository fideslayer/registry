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
