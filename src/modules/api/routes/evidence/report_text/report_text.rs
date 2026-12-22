/// Report text composition.
#[path = "composition.rs"]
mod composition;
/// Runtime failure text rendering.
#[path = "failure.rs"]
mod failure;
/// Container snapshot text rendering.
#[path = "snapshot.rs"]
mod snapshot;

pub(crate) use composition::describe_report;
pub(crate) use failure::runtime_failure;
