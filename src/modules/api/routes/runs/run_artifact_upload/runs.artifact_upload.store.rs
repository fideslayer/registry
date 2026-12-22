use std::{fs, path::Path};

use sea_query::{Alias, Query};
use uuid::Uuid;

use super::request::{
    UploadRunArtifactRequest, UploadedRunArtifact, ValidatedRunArtifact, RUN_ARTIFACTS, UPLOAD_PREFIX,
};
use super::rules::validate_run_artifact;
use crate::modules::api::query::execute;
use crate::modules::api::service::{
    artifacts_route::safe_relative_artifact_path, load_run, now_iso, ApiError,
    runs_lifecycle_service::runs_lifecycle_result::ensure_open_local_agent_run,
};

/// Applies the result gate, validates the file, and writes its bytes and row inside an open transaction.
pub(crate) fn upload_locked(
    db: &mut postgres::Client,
    artifacts_dir: &Path,
    run_id: &str,
    request: UploadRunArtifactRequest,
) -> Result<UploadedRunArtifact, ApiError> {
    db.query("SELECT 1 FROM runs WHERE id = $1 FOR UPDATE", &[&run_id]).map_err(ApiError::read)?;
    let stored = load_run(db, run_id)?.ok_or(ApiError::NotFound)?;
    ensure_open_local_agent_run(&stored.run)?;
    let upload = validate_run_artifact(request)?;
    store_upload(db, artifacts_dir, run_id, upload)
}

/// Records the metadata row, then writes the bytes under the artifacts root.
fn store_upload(
    db: &mut postgres::Client,
    artifacts_dir: &Path,
    run_id: &str,
    upload: ValidatedRunArtifact,
) -> Result<UploadedRunArtifact, ApiError> {
    let id = Uuid::new_v4().to_string();
    let path = format!("{UPLOAD_PREFIX}{id}.{}", upload.extension);
    let relative = safe_relative_artifact_path(&path)?;
    let size_bytes = i64::try_from(upload.bytes.len()).unwrap_or(i64::MAX);
    execute(
        db,
        Query::insert()
            .into_table(Alias::new(RUN_ARTIFACTS))
            .columns([
                Alias::new("id"),
                Alias::new("run_id"),
                Alias::new("kind"),
                Alias::new("name"),
                Alias::new("content_type"),
                Alias::new("size_bytes"),
                Alias::new("path"),
                Alias::new("created_at"),
            ])
            .values_panic([
                id.into(),
                run_id.to_string().into(),
                upload.kind.clone().into(),
                upload.name.clone().into(),
                upload.content_type.to_string().into(),
                size_bytes.into(),
                path.clone().into(),
                now_iso().into(),
            ])
            .to_owned(),
    )?;
    let full_path = artifacts_dir.join(relative);
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&full_path, &upload.bytes)?;
    Ok(UploadedRunArtifact {
        kind: upload.kind,
        name: upload.name,
        content_type: upload.content_type.to_string(),
        url: format!("/artifacts/{path}"),
        size_bytes,
    })
}
