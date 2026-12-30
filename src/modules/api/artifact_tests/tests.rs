use super::*;

#[path = "test_support.rs"]
mod artifact_test_support;
use artifact_test_support::*;
#[path = "../artifact_access_tests/access_tests.rs"]
/// Verifies the artifact route requires sign-in and workspace access.
mod artifact_access_tests;
#[path = "../artifact_access_tests/app_support.rs"]
mod artifact_app_support;
#[path = "../artifact_access_tests/auth_support.rs"]
mod artifact_auth_support;
#[path = "../artifact_access_tests/gateway_support.rs"]
mod artifact_gateway_support;
#[path = "../artifact_access_tests/gateway_tests.rs"]
/// Verifies the artifact route with a signed gateway context.
mod artifact_gateway_tests;
#[path = "mount_mapping.rs"]
/// Verifies container artifact mounts map to project storage.
mod artifact_mount_mapping_tests;
#[path = "route_runtime_path.rs"]
/// Verifies the artifact route serves recorded runtime files.
mod artifact_route_runtime_path_tests;
#[path = "runtime_path.rs"]
/// Verifies recorded artifacts resolve to their runtime storage paths.
mod artifact_runtime_path_tests;
#[path = "../artifact_access_tests/seed_support.rs"]
mod artifact_seed_support;
#[path = "../artifact_signed_url_tests/signed_link_http_tests.rs"]
/// Verifies signed artifact links over HTTP.
mod artifact_signed_url_tests;
#[path = "url_matching.rs"]
/// Verifies artifact lookup requires the exact recorded URL.
mod artifact_url_matching_tests;

/// Preserves artifact `OpenAPI` response-status coverage.
#[path = "openapi.rs"]
mod openapi_tests;
