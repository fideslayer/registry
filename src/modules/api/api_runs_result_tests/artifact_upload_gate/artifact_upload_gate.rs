use super::artifact_upload_gate_support::{png_upload, ready_local_agent, seeded, PNG};
use crate::modules::api::service::runs_lifecycle_service::artifact_upload_controller::{
    lookup::uploaded_artifact_bytes, upload_run_artifact_state,
};
use crate::modules::api::service::AppState;

/// The bytes the database holds for the file at `url`.
fn stored_bytes(state: &AppState, url: &str) -> Vec<u8> {
    let path = url.trim_start_matches("/artifacts/");
    state
        .with_db(|db| uploaded_artifact_bytes(db, path))
        .expect("read")
        .expect("stored bytes")
}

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
    assert_eq!(stored_bytes(&state, &stored.url), PNG);
}

#[test]
fn client_label_never_shapes_the_stored_path() {
    let (state, run_id, _artifacts) = seeded("label", ready_local_agent());
    let stored =
        upload_run_artifact_state(&state, &run_id, png_upload("../../escape")).expect("stored");
    assert_eq!(stored.name, "../../escape");
    assert!(!stored.url.contains("escape"));
    assert_eq!(stored_bytes(&state, &stored.url), PNG);
}
