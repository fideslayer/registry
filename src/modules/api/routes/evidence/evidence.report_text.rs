/// Report text composition.
#[path = "evidence.report_text.composition.rs"]
mod composition;
/// Runtime failure text rendering.
#[path = "evidence.report_text.failure.rs"]
mod failure;
/// Container snapshot text rendering.
#[path = "evidence.report_text.snapshot.rs"]
mod snapshot;

pub(crate) use composition::describe_report;
pub(crate) use failure::runtime_failure;
