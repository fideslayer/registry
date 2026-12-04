use super::workspace_proxy_test_support::{spawn_auth_service, spawn_registry};

#[path = "workspace_detail_identifier_encoding_tests.rs"]
/// Verifies workspace identifiers remain percent-encoded across the proxy.
mod workspace_detail_identifier_encoding_tests;
#[path = "workspace_detail_proxy_tests.rs"]
/// Verifies workspace detail requests proxy caller authentication safely.
mod workspace_detail_proxy_tests;
#[path = "workspace_detail_status_tests.rs"]
/// Verifies Auth Service errors retain their HTTP status semantics.
mod workspace_detail_status_tests;
