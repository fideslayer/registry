use super::*;

#[path = "test_support.rs"]
mod artifact_test_support;
use artifact_test_support::*;
#[path = "mount_mapping.rs"]
/// Verifies container artifact mounts map to project storage.
mod artifact_mount_mapping_tests;
#[path = "route_runtime_path.rs"]
/// Verifies the artifact route serves recorded runtime files.
mod artifact_route_runtime_path_tests;
#[path = "runtime_path.rs"]
/// Verifies recorded artifacts resolve to their runtime storage paths.
mod artifact_runtime_path_tests;
#[path = "../artifact_signed_url_tests/signed_link_http_tests.rs"]
/// Verifies signed artifact links over HTTP.
mod artifact_signed_url_tests;
#[path = "url_matching.rs"]
/// Verifies artifact lookup requires the exact recorded URL.
mod artifact_url_matching_tests;

/// Preserves artifact `OpenAPI` response-status coverage.
#[path = "openapi.rs"]
mod openapi_tests;
