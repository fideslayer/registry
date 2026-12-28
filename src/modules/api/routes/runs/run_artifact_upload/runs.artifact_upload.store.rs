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
    db.query("SELECT 1 FROM runs WHERE id = $1 FOR UPDATE", &[&run_id])?;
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
    write_artifact_file(artifacts_dir, &relative, run_id, &upload.bytes)?;
    Ok(UploadedRunArtifact {
        kind: upload.kind,
        name: upload.name,
        content_type: upload.content_type.to_string(),
        url: format!("/artifacts/{path}"),
        size_bytes,
    })
}

/// Creates the parent directory and writes the bytes. A failed write logs one error with the run id, then returns it.
fn write_artifact_file(
    artifacts_dir: &Path,
    relative: &Path,
    run_id: &str,
    bytes: &[u8],
) -> Result<(), ApiError> {
    let full_path = artifacts_dir.join(relative);
    let written = full_path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&full_path, bytes));
    if let Err(error) = &written {
        tracing::error!(run_id = %run_id, error = %error, "run artifact write failed");
    }
    written.map_err(ApiError::Io)
}

#[cfg(test)]
mod store_tests {
    use opentelemetry::trace::TracerProvider as _;
    use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
    use tracing_subscriber::layer::SubscriberExt;

    use super::*;

    #[test]
    fn failed_write_logs_one_error_and_returns_io() {
        let root = std::env::temp_dir().join(format!("artifact-write-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test root");
        // A file where a directory must go: create_dir_all cannot succeed under it.
        let blocker = root.join("not-a-directory");
        fs::write(&blocker, b"x").expect("write blocker file");
        let exporter = InMemorySpanExporter::default();
        let provider = SdkTracerProvider::builder()
            .with_simple_exporter(exporter.clone())
            .build();
        let subscriber = tracing_subscriber::registry()
            .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));

        let result = tracing::subscriber::with_default(subscriber, || {
            tracing::info_span!("artifact_write").in_scope(|| {
                write_artifact_file(&blocker, Path::new("run-upload-test.png"), "run-1", b"bytes")
            })
        });

        assert!(matches!(result, Err(ApiError::Io(_))));
        provider.force_flush().expect("flush spans");
        let spans = exporter.get_finished_spans().expect("finished spans");
        let errors: Vec<_> = spans
            .iter()
            .flat_map(|span| span.events.iter())
            .filter(|event| event.name == "run artifact write failed")
            .collect();
        assert_eq!(errors.len(), 1);
        let level = errors[0].attributes.iter().find(|kv| kv.key.as_str() == "level");
        assert_eq!(level.map(|kv| kv.value.as_str()).as_deref(), Some("ERROR"));
        let run_id = errors[0].attributes.iter().find(|kv| kv.key.as_str() == "run_id");
        assert_eq!(run_id.map(|kv| kv.value.as_str()).as_deref(), Some("run-1"));
        fs::remove_dir_all(&root).expect("remove test root");
    }
}
