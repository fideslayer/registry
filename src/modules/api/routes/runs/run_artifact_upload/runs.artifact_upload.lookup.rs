use std::path::{Path, PathBuf};

use sea_query::{Alias, Expr, ExprTrait, Order, Query};
use serde_json::Value;

use super::request::{UploadedRunArtifact, RUN_ARTIFACTS};
use crate::modules::api::query::query_map;
use crate::modules::api::service::{artifacts_route::safe_relative_artifact_path, ApiError};

/// Loads the uploaded artifacts of one Run as the artifact values that evidence lists carry, oldest first.
pub(crate) fn load_run_artifacts(
    db: &mut postgres::Client,
    run_id: &str,
) -> Result<Vec<Value>, ApiError> {
    let uploads = query_map(
        db,
        Query::select()
            .columns([
                Alias::new("kind"),
                Alias::new("name"),
                Alias::new("content_type"),
                Alias::new("size_bytes"),
                Alias::new("path"),
            ])
            .from(Alias::new(RUN_ARTIFACTS))
            .and_where(Expr::col(Alias::new("run_id")).eq(run_id))
            .order_by(Alias::new("created_at"), Order::Asc)
            .order_by(Alias::new("id"), Order::Asc)
            .to_owned(),
        |row| {
            let path: String = row.try_get(4)?;
            Ok(UploadedRunArtifact {
                kind: row.try_get(0)?,
                name: row.try_get(1)?,
                content_type: row.try_get(2)?,
                size_bytes: row.try_get(3)?,
                url: format!("/artifacts/{path}"),
            })
        },
    )?;
    uploads
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(ApiError::from)
}

/// Resolves an uploaded file name to its stored file, when the Run that uploaded it is one of `run_ids`.
pub(crate) fn uploaded_artifact_file(
    db: &mut postgres::Client,
    artifacts_dir: &Path,
    run_ids: &[String],
    path: &str,
) -> Result<Option<PathBuf>, ApiError> {
    if run_ids.is_empty() {
        return Ok(None);
    }
    // `path` is unique, so this reads at most one row. The owning Run is checked in Rust, which keeps
    // the query free of an `IN` list that grows with every Run in the workspace.
    let owners = uploading_run_ids(db, path)?;
    if !owners.iter().any(|owner| run_ids.contains(owner)) {
        return Ok(None);
    }
    Ok(Some(artifacts_dir.join(safe_relative_artifact_path(path)?)))
}

/// Returns the ids of the Runs that uploaded the stored file `path`.
pub(crate) fn uploading_run_ids(
    db: &mut postgres::Client,
    path: &str,
) -> Result<Vec<String>, ApiError> {
    query_map(
        db,
        Query::select()
            .column(Alias::new("run_id"))
            .from(Alias::new(RUN_ARTIFACTS))
            .and_where(Expr::col(Alias::new("path")).eq(path))
            .to_owned(),
        |row| row.try_get::<_, String>(0),
    )
}

/// The bytes of one uploaded file; `None` when the path is no upload or its row predates the column.
pub(crate) fn uploaded_artifact_bytes(
    db: &mut postgres::Client,
    path: &str,
) -> Result<Option<Vec<u8>>, ApiError> {
    let row = db
        .query_opt("SELECT data FROM run_artifacts WHERE path = $1", &[&path])
        .map_err(ApiError::read)?;
    Ok(row.and_then(|row| row.get::<_, Option<Vec<u8>>>(0)))
}

#[cfg(test)]
#[path = "runs.artifact_upload.lookup_tests.rs"]
mod lookup_tests;
