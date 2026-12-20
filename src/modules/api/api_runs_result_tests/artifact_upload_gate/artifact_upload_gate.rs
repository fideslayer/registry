use super::artifact_upload_gate_support::{png_upload, ready_local_agent, seeded, PNG};
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::upload_run_artifact_state;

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
