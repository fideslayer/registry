use super::*;

#[test]
fn swagger_openapi_covers_every_mounted_rest_operation() {
    let document = openapi_document();
    let paths = document
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .expect("OpenAPI document should expose paths");

    for operation in documented_rest_operations() {
        assert!(
            paths.contains_key(&operation.path),
            "missing OpenAPI path {}",
            operation.path
        );
        let path = &paths[&operation.path];
        assert!(
            path.get(operation.method).is_some(),
            "missing OpenAPI operation {} {}",
            operation.method,
            operation.path
        );
    }
}
