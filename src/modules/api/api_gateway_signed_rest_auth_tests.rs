use super::*;

use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::sync::Arc;

include!("api_workspace_export_test_support.rs");
include!("api_gateway_signed_rest_auth_signing_core.rs");
include!("api_gateway_signed_rest_auth_signing_support.rs");
include!("api_gateway_signed_rest_auth_harness_support.rs");
include!("api_gateway_signed_rest_auth_export_authorization_tests.rs");
include!("api_gateway_signed_rest_auth_export_rejection_tests.rs");
include!("api_gateway_signed_rest_auth_export_credential_tests.rs");
include!("api_gateway_signed_rest_auth_mode_tests.rs");
include!("api_gateway_signed_rest_auth_create_system_tests.rs");
include!("api_gateway_signed_rest_auth_update_system_tests.rs");
include!("api_gateway_signed_rest_auth_gate_rollback_tests.rs");
include!("api_gateway_signed_rest_auth_update_system_credential_tests.rs");
include!("api_gateway_signed_rest_auth_scope_create_tests.rs");
include!("api_gateway_signed_rest_auth_scope_update_tests.rs");
include!("api_gateway_signed_rest_auth_enforcement_update_tests.rs");
include!("mcp_system_tools/tests.rs");
include!("mcp_system_tools/github_repository_tests.rs");
include!("mcp_settings_tools/tests.rs");
include!("mcp_system_tools/lifecycle_tests.rs");
include!("api_gateway_signed_rest_auth_scope_invalid_tests.rs");
include!("api_gateway_signed_rest_auth_run_result_tests.rs");
include!("api_gateway_signed_rest_auth_origin_tests.rs");
include!("api_gateway_signed_rest_auth_origin_ui_tests.rs");
include!("api_gateway_signed_rest_auth_context_v2_tests.rs");
include!("api_gateway_signed_rest_auth_context_enum_tests.rs");
include!("api_gateway_signed_rest_auth_switch_tests.rs");
include!("mcp_settings_tools/switch_tests.rs");
include!("mcp_pr_validation_tools/tests.rs");
include!("api_gateway_signed_rest_auth_switch_denial_tests.rs");
include!("api_gateway_signed_rest_auth_record_tests.rs");
