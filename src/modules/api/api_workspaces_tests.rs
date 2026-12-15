use super::*;

include!("api_workspaces_test_settings.rs");

#[path = "api_workspace_proxy_authorization_tests.rs"]
mod workspace_proxy_authorization_tests;
#[path = "workspace_proxy_registry_server.rs"]
mod workspace_proxy_registry_server;

#[path = "workspace_invitation_tests/api_workspace_invitation_test_support.rs"]
mod workspace_invitation_test_support;

#[path = "workspace_invitation_tests/api_workspace_invitation_request_assertions.rs"]
mod workspace_invitation_request_assertions;

#[path = "workspace_invitation_tests/api_workspace_invitation_tests.rs"]
mod workspace_invitation_tests;

#[path = "api_request_span_tests.rs"]
mod request_span_tests;
