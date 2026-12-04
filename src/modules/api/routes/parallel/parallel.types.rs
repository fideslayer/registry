#[path = "parallel.policy_contract.rs"]
/// Defines parallel-agent policy contracts.
mod policy_contract;
#[path = "parallel.outcome_contract.rs"]
/// Defines observed child-agent outcome contracts.
mod outcome_contract;
#[path = "parallel.review_contract.rs"]
/// Defines aggregate parallelism review contracts.
mod review_contract;
#[path = "parallel.parent_review_contract.rs"]
/// Defines parent-review result contracts.
mod parent_review_contract;

pub use outcome_contract::AgentOutcome;
pub use parent_review_contract::{ParentReviewResult, ParentVerdict};
pub use policy_contract::{AgentPolicy, AgentRoleAssignment, ParallelismStatus};
pub use review_contract::ParallelismReview;
