use base64::{engine::general_purpose::STANDARD, Engine};

use super::*;

/// Eight-byte PNG signature, enough for a valid upload.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn request(kind: &str, name: &str, content_type: &str, bytes: &[u8]) -> UploadRunArtifactRequest {
    UploadRunArtifactRequest {
        kind: kind.to_string(),
        name: name.to_string(),
        content_type: content_type.to_string(),
        data_base64: STANDARD.encode(bytes),
    }
}

fn is_bad_request(result: &Result<ValidatedRunArtifact, ApiError>) -> bool {
    matches!(result, Err(ApiError::BadRequest(_)))
}

#[test]
fn accepts_png_and_trims_the_label() {
    let upload = validate_run_artifact(request("screenshot", "  home  ", "image/png", PNG))
        .expect("png accepted");
    assert_eq!(upload.name, "home");
    assert_eq!((upload.content_type, upload.extension), ("image/png", "png"));
    assert_eq!(upload.bytes, PNG);
}

#[test]
fn every_allowed_content_type_maps_to_an_extension() {
    let allowed = [
        ("image/png", "png"),
        ("image/jpeg", "jpg"),
        ("text/plain", "txt"),
        ("application/json", "json"),
    ];
    for (content_type, extension) in allowed {
        let upload = validate_run_artifact(request("build_log", "log", content_type, b"x"))
            .expect("allowed content type");
        assert_eq!((upload.content_type, upload.extension), (content_type, extension));
    }
}

#[test]
fn rejects_content_types_outside_the_allow_list() {
    for content_type in ["text/html", "application/octet-stream", "image/gif", ""] {
        let result = validate_run_artifact(request("screenshot", "x", content_type, PNG));
        assert!(is_bad_request(&result), "{content_type} must be rejected");
    }
}

#[test]
fn rejects_unknown_kinds() {
    let result = validate_run_artifact(request("audio", "x", "image/png", PNG));
    assert!(is_bad_request(&result));
}

#[test]
fn rejects_blank_or_unprintable_labels() {
    for name in ["", "   ", "tab\there", "line\nbreak"] {
        let result = validate_run_artifact(request("screenshot", name, "image/png", PNG));
        assert!(is_bad_request(&result), "{name:?} must be rejected");
    }
    let long = "n".repeat(MAX_NAME_CHARS + 1);
    assert!(is_bad_request(&validate_run_artifact(request("screenshot", &long, "image/png", PNG))));
}

#[test]
fn rejects_empty_and_non_base64_bodies() {
    assert!(is_bad_request(&validate_run_artifact(request("screenshot", "x", "image/png", b""))));
    let not_base64 = UploadRunArtifactRequest {
        data_base64: "!!not base64!!".to_string(),
        ..request("screenshot", "x", "image/png", PNG)
    };
    assert!(is_bad_request(&validate_run_artifact(not_base64)));
}

#[test]
fn accepts_a_file_at_the_size_cap_and_refuses_one_byte_more() {
    let at_cap: Vec<u8> = vec![7; MAX_RUN_ARTIFACT_BYTES];
    assert!(validate_run_artifact(request("build_log", "big", "text/plain", &at_cap)).is_ok());

    let over: Vec<u8> = vec![7; MAX_RUN_ARTIFACT_BYTES + 1];
    let result = validate_run_artifact(request("build_log", "big", "text/plain", &over));
    assert!(matches!(result, Err(ApiError::PayloadTooLarge(_))));
}

#[path = "runs.artifact_upload.video_tests.rs"]
mod video_tests;
