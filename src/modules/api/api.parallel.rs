//! Parallel-run review projections organized by outcome decoding and parent policy.

#[path = "parallel/outcomes.rs"]
/// Decodes child-agent outcome records.
mod outcomes;
#[path = "parallel/parent_review.rs"]
/// Computes parent review verdicts and actions.
mod parent_review;
#[path = "parallel/review.rs"]
/// Projects agent policy and child outcomes into parallelism state.
mod review;

pub(crate) use parent_review::parent_review_result;
pub(crate) use review::parallelism_review;
