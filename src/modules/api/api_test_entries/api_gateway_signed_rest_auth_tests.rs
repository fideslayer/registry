use super::*;

use axum::{
    body::Body,
    extract::Path,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::sync::Arc;
use tower::ServiceExt;

include!("../workspace_export/test_support.rs");
include!("../gateway_signed_rest_auth/signing_core.rs");
include!("../gateway_signed_rest_auth/signing_support.rs");
include!("../gateway_signed_rest_auth/harness_support.rs");
include!("../gateway_signed_rest_auth/export_authorization_tests.rs");
include!("../gateway_signed_rest_auth/export_rejection_tests.rs");
include!("../gateway_signed_rest_auth/export_credential_tests.rs");
include!("../gateway_signed_rest_auth/mode_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/create_system_tests.rs");
include!("../gateway_signed_rest_auth/list_routes/list_gateway_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/update_system_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/gate_rollback_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/update_system_credential_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/scope_create_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/scope_update_tests.rs");
include!("../gateway_signed_rest_auth/system_writes/enforcement_update_tests.rs");
include!("../gateway_auth_tests/scope_invalid.rs");
include!("../gateway_auth_tests/run_result.rs");
include!("../gateway_signed_rest_auth/artifact_upload/support.rs");
include!("../gateway_signed_rest_auth/artifact_upload/real_check.rs");
include!("../gateway_signed_rest_auth/artifact_upload/signed_link.rs");
include!("../gateway_signed_rest_auth/origin_context/origin_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/origin_ui_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/context_v2_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/context_v2_names_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/context_v2_name_text_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/context_enum_tests.rs");
include!("../gateway_signed_rest_auth/origin_context/switch_tests.rs");
include!("../gateway_auth_tests/switch_denial.rs");
include!("../gateway_signed_rest_auth/switch_record/record_tests.rs");
