use super::artifact_upload_gate_support::{png_upload, ready_local_agent, seeded};
use super::*;
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::{
    request::UploadRunArtifactRequest, upload_run_artifact_state,
};

#[test]
fn hosted_or_finished_runs_refuse_uploads_with_bad_request() {
    let hosted = Run {
        execution_target: Some(RunExecutionTarget::Remote),
        ..ready_local_agent()
    };
    let (state, run_id, _artifacts) = seeded("hosted", hosted);
    let result = upload_run_artifact_state(&state, &run_id, png_upload("x"));
    assert!(matches!(result, Err(ApiError::BadRequest(_))), "{result:?}");

    let done = Run {
        status: RunStatus::Done,
        ..ready_local_agent()
    };
    let (state, run_id, _artifacts) = seeded("done", done);
    let result = upload_run_artifact_state(&state, &run_id, png_upload("x"));
    assert!(matches!(result, Err(ApiError::BadRequest(_))), "{result:?}");
}

#[test]
fn run_with_a_result_refuses_uploads_with_conflict() {
    let submitted = Run {
        steps: Some(vec![step("open", StepStatus::Passed, Vec::new())]),
        ..ready_local_agent()
    };
    let (state, run_id, _artifacts) = seeded("submitted", submitted);
    let result = upload_run_artifact_state(&state, &run_id, png_upload("x"));
    assert!(matches!(result, Err(ApiError::Conflict(_))), "{result:?}");
}

#[test]
fn refused_upload_writes_no_file_and_no_row() {
    let (state, run_id, _artifacts) = seeded("refused", ready_local_agent());
    let bad_kind = UploadRunArtifactRequest {
        kind: "video".to_string(),
        ..png_upload("x")
    };
    assert!(matches!(
        upload_run_artifact_state(&state, &run_id, bad_kind),
        Err(ApiError::BadRequest(_))
    ));
    let rows = state.with_db(|db| {
        Ok(db
            .query("SELECT 1 FROM run_artifacts WHERE run_id = $1", &[&run_id])?
            .len())
    });
    assert_eq!(rows.expect("count"), 0);
    let files = std::fs::read_dir(&state.settings.artifacts_dir).expect("artifacts dir");
    assert_eq!(files.count(), 0, "refused upload wrote a file");
}
