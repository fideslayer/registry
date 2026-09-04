include!("api_artifacts_tests_parts/part_1.rs");
include!("api_artifacts_tests_parts/part_2.rs");

/// Preserves artifact `OpenAPI` response-status coverage.
#[path = "api_artifacts_openapi_tests.rs"]
mod openapi_tests;
