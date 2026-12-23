#[path = "../run_result_review/runs.request.review.rs"]
/// Request DTO for recording a human Run review.
mod review;
#[path = "../run_request/runs.request.flow_creation.rs"]
/// Request DTO for creating a ready manual Run from a Flow.
mod flow_creation;
#[path = "../run_request/runs.request.execution.rs"]
/// Request DTO for choosing how a ready Run is executed.
mod execution;
#[path = "../run_stop/runs.request.stop.rs"]
/// Request DTO for stopping a Run.
mod stop;
#[path = "../run_request/runs.request.creation.rs"]
/// Request DTO for creating a persisted Run.
mod creation;
#[path = "../run_result_review/runs.request.result.rs"]
/// Request DTO for submitting a local-agent Run result.
mod result;
#[path = "../run_request/runs.request.update.rs"]
/// Request DTO for changing editable Run review fields.
mod update;

pub use creation::CreateRunRequest;
pub use execution::ExecuteRunRequest;
pub use flow_creation::{CreateRunForFlowRequest, RunGithubContext};
pub use result::SubmitRunResultRequest;
pub use review::ReviewRequest;
pub use stop::StopRequest;
pub use update::UpdateRunRequest;
