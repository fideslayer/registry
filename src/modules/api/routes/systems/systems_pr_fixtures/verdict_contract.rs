use serde_json::Value;

/// A missing verdict also carries the error contract; `trace_id` is random, so check and drop it.
pub(super) fn strip(mut body: Value) -> Value {
    if let Some(reason) = body.get("reason").cloned() {
        let fields = body.as_object_mut().unwrap();
        assert_eq!(fields.remove("code"), Some(reason));
        let error = fields.remove("error").unwrap();
        assert!(!error.as_str().unwrap().contains("System settings"));
        assert!(fields.remove("trace_id").is_some());
    }
    body
}
