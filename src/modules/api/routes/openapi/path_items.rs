use serde_json::{json, Map, Value};

use super::super::documented_rest_operations;

/// Builds one operation object for a Swagger path item.
#[path = "path_items/operation_document.rs"]
mod operation_document;

/// Builds the `paths` object for every documented REST operation.
pub(super) fn openapi_paths() -> Value {
    let mut paths = Map::new();
    for operation in documented_rest_operations() {
        let entry = paths
            .entry(operation.path.clone())
            .or_insert_with(|| json!({}));
        let path_item = entry
            .as_object_mut()
            .expect("OpenAPI path item should be an object");
        path_item.insert(
            operation.method.to_string(),
            operation_document::operation_document(&operation),
        );
    }
    Value::Object(paths)
}
