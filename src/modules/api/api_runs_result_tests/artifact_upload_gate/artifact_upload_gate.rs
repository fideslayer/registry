use super::artifact_upload_gate_support::{png_upload, ready_local_agent, seeded, PNG};
use super::*;
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::{
    request::UploadRunArtifactRequest, upload_run_artifact_state,
};

#[test]
fn ready_local_agent_run_stores_the_file_and_its_row() {
    let (state, run_id, _artifacts) = seeded("accept", ready_local_agent());
    let stored = upload_run_artifact_state(&state, &run_id, png_upload("home")).expect("stored");
    assert_eq!(stored.content_type, "image/png");
    assert_eq!(
        stored.size_bytes,
        i64::try_from(PNG.len()).expect("small file")
    );
    assert!(stored.url.starts_with("/artifacts/run-upload-"));
    assert!(std::path::Path::new(&stored.url)
        .extension()
        .is_some_and(|ext| ext == "png"));
    let relative = stored.url.trim_start_matches("/artifacts/");
    let bytes = std::fs::read(state.settings.artifacts_dir.join(relative)).expect("file");
    assert_eq!(bytes, PNG);
}

#[test]
fn client_label_never_shapes_the_stored_path() {
    let (state, run_id, _artifacts) = seeded("label", ready_local_agent());
    let stored =
        upload_run_artifact_state(&state, &run_id, png_upload("../../escape")).expect("stored");
    assert_eq!(stored.name, "../../escape");
    assert!(!stored.url.contains("escape"));
    assert!(state
        .settings
        .artifacts_dir
        .join(stored.url.trim_start_matches("/artifacts/"))
        .is_file());
}

#[test]
fn a_planned_video_is_refused_until_the_step_cites_the_upload() {
    let (state, run_id, _artifacts) = seeded("planned", ready_local_agent());
    let flow_id = state
        .with_db(|db| {
            Ok(load_run(db, &run_id)?
                .ok_or(ApiError::NotFound)?
                .run
                .flow_id)
        })
        .expect("run");
    let plan = serde_json::json!({
        "status": "approved", "approved_by_kind": "agent", "created_at": "now",
        "areas": [{"id": "area-1", "kind": "look_ui", "title": "Sign in", "files": ["a.css"],
            "flow_id": flow_id, "flow_name": "F", "decision": "covered",
            "not_applicable_reason": null, "proposed_flow": null,
            "artifacts": [{"step_key": "open", "kind": "video", "title": "Sign in"}]}]
    })
    .to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO run_plans (run_id, plan, updated_at) VALUES ($1, $2, 'now')",
                &[&run_id, &plan],
            )?;
            Ok(())
        })
        .expect("plan");
    let result = |url: &str| result_request(vec![step("open", StepStatus::Passed, vec![url])]);
    let refused = submit_run_result_state(&state, &run_id, result("/artifacts/none.webm"));
    assert!(
        matches!(&refused, Err(ApiError::BadRequest(text)) if text.contains("video `Sign in`")),
        "{refused:?}"
    );
    let upload = UploadRunArtifactRequest {
        kind: "video".to_string(),
        content_type: "video/webm".to_string(),
        ..png_upload("Sign in")
    };
    let stored = upload_run_artifact_state(&state, &run_id, upload).expect("stored");
    submit_run_result_state(&state, &run_id, result(&stored.url)).expect("accepted");
}
