#[path = "workspace_archive_conflict_tests.rs"]
/// Verifies archive conflict responses reach Registry callers.
mod workspace_archive_conflict_tests;
#[path = "workspace_proxy/archive_proxy.rs"]
/// Verifies archive actions retain their Auth Service proxy contract.
mod workspace_archive_proxy_tests;
#[path = "workspace_proxy/create_proxy.rs"]
/// Verifies creation requests retain their Auth Service payload contract.
mod workspace_create_proxy_tests;
#[path = "workspace_proxy/update_proxy.rs"]
/// Verifies updates retain encoded identifiers and proxied payloads.
mod workspace_update_proxy_tests;
