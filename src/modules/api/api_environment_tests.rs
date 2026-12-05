use super::*;

#[path = "environment_test_support.rs"]
mod environment_test_support;
use environment_test_support::*;
#[path = "environment_manager_payload_tests.rs"]
/// Verifies manager payload environment serialization.
mod environment_manager_payload_tests;
#[path = "environment_resolution_tests.rs"]
/// Verifies Runs resolve their environment from the System or shared list.
mod environment_resolution_tests;
#[path = "environment_startup_task_tests.rs"]
/// Verifies environment selection becomes startup task context.
mod environment_startup_task_tests;
#[path = "environment_workspace_context_tests.rs"]
/// Verifies workspace environments are first-class run context.
mod environment_workspace_context_tests;
