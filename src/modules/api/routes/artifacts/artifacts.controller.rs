/// Artifact HTTP read handling.
#[path = "artifacts.controller.read.rs"]
mod read;
/// Artifact path validation.
#[path = "artifacts.controller.path_validation.rs"]
mod path_validation;
/// Stored runtime artifact lookup.
#[path = "artifacts.controller.record_lookup.rs"]
mod record_lookup;
/// Signed artifact link handlers.
#[path = "artifacts.controller.signed_url.rs"]
mod signed_url;
/// Signed artifact link signing and verification.
#[path = "artifacts.controller.signed_url_token.rs"]
pub(crate) mod signed_url_token;

pub(crate) use read::{__path_artifact, artifact};
pub(crate) use signed_url::{
    __path_create_signed_url, __path_signed_artifact, create_signed_url, signed_artifact,
    SignedArtifactUrl,
};
#[cfg(test)]
pub(crate) use signed_url::workspace_artifact_file;
#[cfg(test)]
pub(crate) use record_lookup::recorded_artifact_file;
