use super::*;
#[path = "api_workspace_import_budget_tests.rs"]
mod budget_tests;
use axum::{extract::Path, routing::get, Json, Router};
use std::sync::Arc;

#[path = "api_workspace_import_gate_tests.rs"]
/// Verifies imports refuse the `human_review` gate rule.
mod gate_tests;
#[path = "api_workspace_import_idempotence_tests.rs"]
mod idempotence_tests;
#[path = "api_workspace_import_persistence_test_support.rs"]
mod persistence_test_support;
#[path = "api_workspace_import_persistence_tests.rs"]
/// Verifies authorized imports persist their System-owned resources.
mod persistence_tests;
#[path = "api_workspace_import_stale_approval_tests.rs"]
/// Verifies authorized imports set and clear the stale approval choice.
mod stale_approval_tests;
