/// Sign-in and workspace checks for artifact reads.
#[path = "artifacts.controller.access.rs"]
mod access;
/// Artifact HTTP read handling.
#[path = "artifacts.controller.read.rs"]
mod read;
/// Artifact path validation.
#[path = "artifacts.controller.path_validation.rs"]
mod path_validation;
pub(crate) use path_validation::safe_relative_artifact_path;
/// Stored runtime artifact lookup.
#[path = "artifacts.controller.record_lookup.rs"]
mod record_lookup;
/// Signed artifact link handlers.
#[path = "signed_url/signed_url.controller.rs"]
mod signed_url;
/// Signed artifact link signing and verification.
#[path = "signed_url/signed_url.token.rs"]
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
