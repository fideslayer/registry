use serde_json::Value;
use utoipa::openapi::OpenApi;

/// Merges endpoint paths and schemas from Utoipa into the product document.
pub(super) fn merge_typed_endpoint_openapi(document: &mut Value, typed: OpenApi) {
    let typed =
        serde_json::to_value(typed).expect("Utoipa typed endpoint document should serialize");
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
    let capabilities = typed["x-capabilities"]
        .as_array()
        .expect("Utoipa typed endpoint capabilities should be an array");
    document["x-capabilities"] = Value::Array(capabilities.clone());
}
