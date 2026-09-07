use super::*;

#[path = "run_review_storage_tests.rs"]
/// Verifies persisted review decisions deserialize correctly.
mod run_review_storage_tests;
#[path = "run_startup_payload_tests.rs"]
/// Verifies run startup task payload construction.
mod run_startup_payload_tests;
#[path = "run_status_inference_tests.rs"]
/// Verifies run status inference and stored-run compatibility.
mod run_status_inference_tests;
#[path = "run_trace_context_tests.rs"]
/// Verifies adapter-owned trace context reaches startup tasks.
mod run_trace_context_tests;
