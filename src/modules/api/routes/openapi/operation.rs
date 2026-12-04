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
