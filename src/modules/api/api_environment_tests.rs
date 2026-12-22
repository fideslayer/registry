use super::*;

#[path = "environment_tests/test_support.rs"]
mod environment_test_support;
use environment_test_support::*;
#[path = "environment_tests/manager_payload.rs"]
/// Verifies manager payload environment serialization.
mod environment_manager_payload_tests;
#[path = "environment_tests/run_resolution.rs"]
/// Verifies a Run resolves its environment from its System list, then the shared list.
mod environment_run_resolution_tests;
#[path = "environment_tests/startup_task.rs"]
/// Verifies environment selection becomes startup task context.
mod environment_startup_task_tests;
#[path = "environment_tests/workspace_context.rs"]
/// Verifies workspace environments are first-class run context.
mod environment_workspace_context_tests;
