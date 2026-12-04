/// Artifact HTTP read handling.
#[path = "artifacts.controller.read.rs"]
mod read;
/// Artifact path validation.
#[path = "artifacts.controller.path_validation.rs"]
mod path_validation;
/// Stored runtime artifact lookup.
#[path = "artifacts.controller.record_lookup.rs"]
mod record_lookup;

pub(crate) use read::{__path_artifact, artifact};
#[cfg(test)]
pub(crate) use record_lookup::recorded_artifact_file;
