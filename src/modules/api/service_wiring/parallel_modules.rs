#[path = "../parallel/parallel.rs"]
/// Parallel-agent review helpers for the product API service.
mod parallel;
#[path = "../parallel/policy.rs"]
/// Provides internal `parallel_policy` behavior.
mod parallel_policy;
#[path = "../routes/parallel/parallel.types.rs"]
/// Provides internal `parallel_types` behavior.
mod parallel_types;
