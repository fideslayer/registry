use serde::{Deserialize, Serialize};

/// Table with one row per uploaded run artifact.
pub(crate) const RUN_ARTIFACTS: &str = "run_artifacts";
/// File-name prefix of uploaded run files. The name stays one path segment, which `/artifacts/{path}` serves.
pub(crate) const UPLOAD_PREFIX: &str = "run-upload-";
/// Largest decoded file an upload accepts, in bytes.
pub(crate) const MAX_RUN_ARTIFACT_BYTES: usize = 5 * 1024 * 1024;
/// Largest decoded video, in bytes. Cloud Run cuts a request at 32 MiB and base64 adds a third.
pub(crate) const MAX_RUN_VIDEO_BYTES: usize = 23 * 1024 * 1024;
/// Largest JSON body the upload route reads: the video cap in base64, plus the other fields.
pub(crate) const MAX_RUN_ARTIFACT_BODY_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request body for uploading one file as evidence of a `local_agent` Run.
pub struct UploadRunArtifactRequest {
    /// Evidence kind: `screenshot`, `video`, `build_log` or `test_summary`.
    pub(crate) kind: String,
    /// Label shown with the file; for a planned artifact, its planned `title`. It never chooses the
    /// stored path.
    pub(crate) name: String,
    /// MIME type: `image/png`, `image/jpeg`, `text/plain`, `application/json`, or for kind `video`
    /// `video/webm` or `video/mp4`.
    pub(crate) content_type: String,
    /// Standard base64 encoding of the file bytes.
    pub(crate) data_base64: String,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
/// One file stored as evidence for a Run.
pub struct UploadedRunArtifact {
    /// Evidence kind of the file.
    pub(crate) kind: String,
    /// Label the local agent gave the file.
    pub(crate) name: String,
    /// MIME type of the stored bytes.
    pub(crate) content_type: String,
    /// Path under `/artifacts/` that serves the bytes.
    pub(crate) url: String,
    /// Stored size in bytes.
    pub(crate) size_bytes: i64,
}

/// An upload that passed every rule, with its decoded bytes.
pub(crate) struct ValidatedRunArtifact {
    /// Evidence kind of the file.
    pub(crate) kind: String,
    /// Trimmed label.
    pub(crate) name: String,
    /// Allowed MIME type.
    pub(crate) content_type: &'static str,
    /// File extension for the stored name.
    pub(crate) extension: &'static str,
    /// Decoded file bytes.
    pub(crate) bytes: Vec<u8>,
}
