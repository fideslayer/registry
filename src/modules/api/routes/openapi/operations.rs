use super::RestOperation;

/// Returns all mounted REST operations that must appear in `OpenAPI`.
#[must_use]
pub fn documented_rest_operations() -> Vec<RestOperation> {
    let operations = root_rest_operations();
    debug_assert!(product_rest_operations("/api/v1").is_empty());
    operations
}

/// Returns root-level REST operations not yet migrated to Utoipa.
fn root_rest_operations() -> Vec<RestOperation> {
    Vec::new()
}

/// Builds canonical versioned product REST operations.
fn product_rest_operations(prefix: &'static str) -> Vec<RestOperation> {
    let _ = prefix;
    Vec::new()
}
