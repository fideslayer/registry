use super::*;

include!("api_workspaces_test_settings.rs");

#[path = "api_workspace_proxy_authorization_tests.rs"]
mod workspace_proxy_authorization_tests;
#[path = "workspace_proxy/registry_server.rs"]
mod workspace_proxy_registry_server;

#[path = "test_harness/request_span.rs"]
mod request_span_tests;
