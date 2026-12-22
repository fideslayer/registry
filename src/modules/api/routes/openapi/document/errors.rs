use serde_json::{json, Value};
use utoipa::{PartialSchema, ToSchema};

use crate::modules::api::service::{ErrorCode, ErrorResponse, Resource};

/// Adds the `ErrorResponse`, `ErrorCode` and `Resource` schemas, and points every error answer at them.
pub(super) fn declare_error_body(document: &mut Value) {
    let schemas = &mut document["components"]["schemas"];
    for (name, schema) in [
        (ErrorResponse::name(), ErrorResponse::schema()),
        (ErrorCode::name(), ErrorCode::schema()),
        (Resource::name(), Resource::schema()),
    ] {
        schemas[name.as_ref()] = serde_json::to_value(schema).expect("schema serializes");
    }
    let content =
        json!({"application/json": {"schema": {"$ref": "#/components/schemas/ErrorResponse"}}});
    let paths = document["paths"].as_object_mut().expect("paths");
    for operation in paths
        .values_mut()
        .filter_map(Value::as_object_mut)
        .flat_map(|path| path.values_mut())
    {
        let Some(responses) = operation
            .get_mut("responses")
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        responses
            .entry("default")
            .or_insert_with(|| json!({"description": "Any other error"}));
        for (status, response) in responses {
            if status == "default" || status.starts_with(['4', '5']) {
                response["content"] = content.clone();
            }
        }
    }
}
